use std::collections::BTreeSet;

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use quote::{
    ToTokens as _,
    format_ident,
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

use crate::integral::cfg::{
    Storage,
    WrapperWide,
};
use crate::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::zmachinery::rt::base::Rt;
use crate::zmachinery::zz_carrier::{
    Carrier,
    HANDLE,
    items_name,
    path_of,
};
use crate::zmachinery::zz_flags::{
    Flag,
    FlagRow,
    FlagSettings,
    Flags,
};
use crate::zmachinery::zz_forward::Table;
use crate::zmachinery::zz_friend::{
    BITFLAG_ROOT,
    Capability,
    Friend,
    Protocol,
    ProtocolCapability,
    ProtocolFriend,
    RuntimeProtocol,
    TryMakeWith,
    upsert_friend,
};
use crate::zmachinery::zz_hide::{
    Envelope,
    HideCfg,
    HideIn,
    Written,
    anchor_expr,
    anchor_path,
};
use crate::zmachinery::zz_lib as zz;
use crate::zmachinery::zz_lib::{
    Failure,
    FnAttrs,
    Key,
    Konst,
    Konsts,
    Messages,
    NUMERIC_LINTS,
    Named,
    Output,
    derive_attr,
    reject_generics,
    repr_transparent,
};
use crate::zmachinery::zz_lit::LitMacro;
use crate::zmachinery::zz_methods_bitflag::{
    self,
    BitOps,
    ENUM_FAILURES,
    EnumSite,
    FlagSite,
    IterKind,
    SERDE_FLAG_EXPECTED,
    SERDE_FLAGS_EXPECTED,
    SerdeRepr,
};
use crate::zmachinery::zz_names::{
    ItemName,
    NameKey,
    Names,
    ResolvedNames,
};
use crate::zmachinery::zz_quote::{
    Emission,
    quote,
    quote_into,
    quote_spanned,
};
use crate::zmachinery::zz_runner::{
    self,
    MkErr,
    MySpanned,
    ToCollection,
};
use crate::zmachinery::zz_values::{
    N,
    Num,
    OPS,
    OpKind,
    OpSpec,
};
use crate::{
    integral,
    marker_tree,
};

pub(crate) fn ekran(
    attr: Box<Cfg>,
    mut item: ItemEnum,
) -> syn::Result<TokenStream> {
    let attributes = derive_attributes(&attr);

    zz::check_attributes(&item, &zz::LINT_ATTRIBUTES, &ITEM_ATTRS, attr.bit)?;
    let Some(repr) = attr.repr
    else {
        return item.span().fail("bitflag requires `repr = <numeric type>`");
    };
    let repr_attr = {
        let it = format_ident!("{}", repr.name());
        quote! { #[repr(#it)] }
    };
    let ty = item.ident.clone();
    let items = item.variants.iter().map(|it| it.ident.clone()).vec();

    reject_generics(&item.generics, "bitflag does not support generic enums")?;
    reject_non_unit_variants(&item)?;
    if items.is_empty() {
        return item.ident.fail("a bitflag needs at least one variant");
    }

    let outer = item.vis.clone();
    let mut envelope = Envelope::new(&*attr, &mut item, attr.tree.as_ref())?;
    envelope.prepare(&mut item);
    for variant in &mut item.variants {
        if let Some((_, expr)) = &mut variant.discriminant {
            *expr = anchor_expr(expr)?;
        }
    }

    let makes_value = attr.bit.has(BitFlag::MakeValue);
    // The value type, its errors, and its parse error take the enum's
    // visibility: `FlagSet::Flag` and the value type's functions name the
    // enum, and a private enum's set of flags is no more visible.
    let maker = Maker::new(ty, repr, attr, items, envelope.beside());
    let value = maker.vl.clone();
    let lit = lit_macro(&maker, envelope.declared(), makes_value)?;
    if makes_value {
        envelope.export(outer.clone(), maker.names.item(BitflagName::Value))?;
    }
    envelope.carrier(
        Names::<IntegralName>::default()
            .resolve(value.clone())
            .get(IntegralName::Items),
    )?;
    let _emission = envelope.emission();
    let lit_definition = lit.as_ref().map(|lit| envelope.lit_definition(lit));
    let lit_guard = lit.as_ref().map(|lit| {
        let names = Names::<IntegralName>::default().resolve(value.clone());
        let carrier = Carrier::new(
            names.get(IntegralName::Items),
            names.get(IntegralName::Handle),
            value.clone(),
            syn::Generics::default(),
        );
        return lit.guard(quote! {}, carrier.ty(), &value, quote! {});
    });
    let lit_items = lit_definition.map(|definition| {
        quote! { #definition #lit_guard }
    });
    let (stream, error_names) = maker.ekran(&envelope)?;
    for name in error_names {
        envelope.export(outer.clone(), name)?;
    }

    return Ok(envelope.finish(
        quote! { #attributes #repr_attr },
        item,
        quote! { #stream #lit_items },
    ));
}

/// The enum's derives: `Clone` and the comparisons follow `konst`; `Copy`
/// always, and `Hash` and `Debug` by their flags.
fn derive_attributes(cfg: &Cfg) -> TokenStream {
    let derive_clone = cfg.wide.konst.derive(quote! { ::core::clone::Clone });
    let derive_comparison = cfg.wide.konst.derive(quote! {
        ::core::cmp::Eq,
        ::core::cmp::PartialEq,
        ::core::cmp::Ord,
        ::core::cmp::PartialOrd
    });
    let derive_copy = derive_attr(quote! { ::core::marker::Copy });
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
    return match makes_value {
        true if int.lit_macro()? => Ok(Some(LitMacro::new(
            &maker.vl,
            &syn::Generics::default(),
            declared,
            &int.lit,
            &maker.messages,
        )?)),
        true => Ok(None),
        false => {
            match int.lit.requested(int.explicit_flag(IntegralFlag::LitMacro)) {
                Some(span) => span
                    .fail("the literal macro needs the generated value type"),
                None => Ok(None),
            }
        }
    };
}

/// What a bitflag enum may write itself, with the flag of typekin's own;
/// its `#[repr]`, `Clone`, `Copy`, and comparisons are always typekin's.
const ITEM_ATTRS: [(zz::ItemAttr, BitFlag); 2] = [
    (zz::ItemAttr::Derive(zz::StdTrait::Debug), BitFlag::Debug),
    (zz::ItemAttr::Derive(zz::StdTrait::Hash), BitFlag::Hash),
];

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
    fn new(int: &integral::cfg::Cfg) -> Self {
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
    /// The repr, as generated code names it.
    el: N,
    ty: Ident,
    vl: Ident,
    cfg: Box<Cfg>,
    items: Vec<Ident>,
    names: ResolvedNames<BitflagName>,
    /// The seal's conversion (`conv_{snake}`).
    fn_conv: Ident,
    /// The value type's raw accessor, `#vl::raw`.
    raw: TokenStream,
    /// The unsigned type of the repr's width, for hexadecimal bits.
    unsigned: N,
    konst: FlagKonst,
    value_text: ValueText,
    /// The value type's failure messages.
    messages: Messages,
    /// The enum's failure messages: its Serde's (`zz_methods_bitflag::
    /// ENUM_FAILURES`), worded for the enum, not the value type.
    enum_messages: Messages,
    /// `{Value}ParseError`, the value type's `FromStr` error under `error =
    /// Name`.
    parse_error: Option<Ident>,
    /// The value type's storage: the primitive, or enum or niche storage
    /// where the nested `integral = [storage = enum]` or
    /// `[storage = niche]` asks for it.
    storage: integral::storage::StoragePlan,
    /// The value type's declared visibility, the enum's.
    value_vis: Visibility,
}

impl Maker {
    pub(crate) fn new(
        ty: Ident,
        repr: N,
        mut cfg: Box<Cfg>,
        items: Vec<Ident>,
        value_vis: Visibility,
    ) -> Self {
        // `value_name` chooses the value type's name.
        let mut names = Names::default();
        if let Some(name) = &cfg.value_name {
            names.choose(BitflagName::Value, name.clone());
        }
        let names = names.resolve(ty.clone());
        let vl = names.get(BitflagName::Value);
        let raw = quote! { #vl::raw };
        let value_text = Self::override_nested(&mut cfg);
        // The value type's text is names and hex bits: its messages, and its
        // integral impls' (the runtime's `FAILURE_SYNTAX`), say so.
        cfg.int.syntax = Some(format!("{} names and hex bits", ty.unraw()));
        let messages = cfg.int.messages(&vl, Num::Int(repr));
        let enum_messages =
            Messages::new(&ty, None, String::new(), &zz::Wording::default());
        let parse_error = cfg.int.wide.error.named().map(|_| {
            return Names::<IntegralName>::default()
                .resolve(vl.clone())
                .get(IntegralName::ParseError);
        });
        let mut this = Self {
            fn_conv: names.get(BitflagName::Conversion),
            raw,
            unsigned: repr.unsigned(),
            konst: FlagKonst::new(&cfg.int),
            value_text,
            messages,
            enum_messages,
            parse_error,
            storage: integral::storage::StoragePlan::primitive(repr),
            value_vis,
            vl,
            el: repr,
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
        // constants (their variants' constants share the namespace) unless
        // the user opts in, and no clamping constructors (a set of flags has
        // no nearest value).
        cfg.int
            .wide
            .storage
            .get_or_insert((Storage::Default, Span::call_site()));
        let domain_consts =
            cfg.int.explicit_flag(IntegralFlag::DomainConsts).is_some();
        let flags = &mut cfg.int.flags;
        for flag in [
            IntegralFlag::MathNot,
            IntegralFlag::Display,
            IntegralFlag::FromStr,
        ] {
            flags.set(flag, false);
        }
        if !domain_consts {
            flags.set(IntegralFlag::DomainConsts, false);
        }
        flags.clear(IntegralFlag::CLAMPED);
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

    /// The value type's own constants share the namespace of the variants'
    /// constants, so none may be a variant's name: `BITS` with an inline
    /// `core_bits`, and `MIN`, `MAX`, and `DOMAIN` with `domain_consts`.
    fn check_variant_constants(&self) -> syn::Result<()> {
        let int = &self.cfg.int;
        let names = Names::<IntegralName>::default().resolve(self.vl.clone());
        let bits = (int.flags.has(IntegralFlag::CoreBits)
            && int.rt_forwards(Table::CoreBits).is_none())
        .then(|| {
            return (
                format_ident!("{CORE_BITS_BITS}"),
                "`core_bits` generates",
                " or write `without = core_bits` in integral = [..]",
            );
        });
        let domain = [
            IntegralName::MinConst,
            IntegralName::MaxConst,
            IntegralName::DomainConst,
        ]
        .map(|key| {
            return (
                names.get(key),
                "`with = domain_consts` generates",
                " or remove `with = domain_consts`",
            );
        });
        let domain = int
            .flags
            .has(IntegralFlag::DomainConsts)
            .then_some(domain)
            .into_iter()
            .flatten();
        for (name, origin, remedy) in bits.into_iter().chain(domain) {
            if let Some(variant) = self.items.iter().find(|it| **it == name) {
                return variant.fail(format!(
                    "{origin} `{}::{name}`, the name of this variant's \
                    constant; rename the variant{remedy}",
                    self.vl,
                ));
            }
        }
        return Ok(());
    }

    /// The value type, its error types, then the lint scope; and the error
    /// types' names, which `hide_in` re-exports.
    pub(crate) fn ekran(
        mut self,
        envelope: &Envelope,
    ) -> syn::Result<(TokenStream, Vec<ItemName>)> {
        self.cfg
            .int
            .resolve_domain(crate::zmachinery::zz_values::Num::Int(
                self.repr,
            ))?;
        // Exact on the resolved domain, before any storage is settled.
        if self.cfg.int.validation.domain_excludes_zero() {
            return self.ty.fail("bitflag integral domain must include zero");
        }
        let repr = crate::zmachinery::zz_values::Num::Int(self.repr);
        let niche = self.cfg.int.settle_niche_storage(repr)?;
        let hull = self.cfg.int.settle_enum_storage(repr)?;
        if let Some(codes) = niche {
            self.storage =
                integral::storage::StoragePlan::niche(self.repr, codes);
        }
        if let Some(hull) = hull {
            let name = Names::<IntegralName>::default()
                .resolve(self.vl.clone())
                .get(IntegralName::StorageEnum);
            self.storage = integral::storage::StoragePlan::enumerated(
                self.repr,
                hull,
                name,
            );
        }
        if self.cfg.int.generates_unsafe(repr) {
            // The bitflag's `unsafe` is reported at the enum's name.
            let span = self.ty.span();
            self.storage = self.storage.clone().unchecked(None, span);
        }
        self.check_variant_constants()?;
        // The value type's validation, or a call of its `is_valid` where
        // that is large (`zz::inlines_validation`), measured with its
        // bindings reserved.
        let inlined = {
            let _reserve = Emission::reserve();
            zz::inlines_validation(
                &self
                    .cfg
                    .int
                    .validation
                    .emit(&quote! { __bits })
                    .to_token_stream(),
            )
        };
        let vl = self.ekran_vl(envelope.is_hidden());
        // The value type's own items, written before its integral core
        // takes the configuration: the scope's items before and after the
        // core's, and the parse error beside the type.
        let (before, after, parse_error) = {
            let bits = quote! { __bits };
            let validation = match inlined {
                true => self.cfg.int.validation.emit(&bits),
                false => {
                    let items = self.vl_items();
                    let is_valid = Names::<IntegralName>::default()
                        .resolve(self.vl.clone())
                        .get(IntegralName::IsValidFn);
                    self.cfg
                        .int
                        .validation
                        .emit_call(&quote! { #items::#is_valid }, &bits)
                }
            };
            let vl_impl = self.ekran_vl_impl();
            let checked_values = self.vl_checked_values();
            let known = self.known_const();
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
            let before = quote! {
                #rt_imports

                #known
            };
            let after = quote! {
                #vl_impl

                #checked_values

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
            };
            (before, after, parse_error)
        };

        let root = self.ekran_root_carrier();
        let value_vis = self.value_vis.clone();
        let storage = self.vl_storage();
        let core = integral::maker::ekran_with(self.vl, self.cfg.int, storage)?;
        let errors = core.ekran_errors(&value_vis);
        let carrier = core.ekran_carrier();
        let impl_int = core.ekran(&value_vis)?;
        let scope = zz::lint_scope(
            NUMERIC_LINTS,
            quote! {
                #before

                #impl_int

                #after
            },
        );
        let parse_error_type = parse_error.as_ref().map(|(it, _)| it);
        let it = quote! {
            #vl

            #carrier
            #root

            #errors
            #parse_error_type

            #scope
        };
        let mut error_names = core.error_names();
        error_names.extend(
            parse_error
                .as_ref()
                .map(|(_, name)| ItemName::derived(name.clone())),
        );

        return Ok((it, error_names));
    }

    /// The enum's carrier beside it, and its handle (ADR 0026).
    fn ekran_root_carrier(&self) -> TokenStream {
        let ty = &self.ty;
        let carrier = Carrier::new(
            self.names.get(BitflagName::Items),
            self.names.get(BitflagName::Handle),
            ty.clone(),
            syn::Generics::default(),
        );
        let declaration = carrier.declaration();
        let handle = carrier.handle();
        return quote! {
            #declaration

            impl #ty {
                #handle
            }
        };
    }

    // ---------------------------------

    /// Declare the value type and its storage enum, or import just the
    /// user-declared type by name. Its structural `PartialEq` comes with
    /// the integral impls.
    fn ekran_vl(
        &self,
        hidden: bool,
    ) -> TokenStream {
        let ty_value = &self.vl;
        if !self.cfg.bit.has(BitFlag::MakeValue) {
            return match hidden {
                true => quote! { use super::#ty_value; },
                false => TokenStream::new(),
            };
        }
        let value_vis = &self.value_vis;
        let derive_clone = self
            .cfg
            .int
            .wide
            .konst
            .derive(quote! { ::core::clone::Clone });
        let derive_comparisons = self.cfg.int.derive_comparisons(false);
        let repr = repr_transparent();
        let field = self.storage.field_type();
        let derive_copy = derive_attr(quote! { ::core::marker::Copy });
        let storage_enum = self
            .storage
            .declaration(&derive_clone, &self.cfg.int.storage_comparisons());

        return quote! {
            #derive_clone
            #derive_comparisons
            #derive_copy
            #repr
            #value_vis struct #ty_value(#field);

            #storage_enum
        };
    }

    /// The value type's inherent methods: the variants' constants, then,
    /// without `rt`, the method table's inline instance.
    fn ekran_vl_impl(&self) -> TokenStream {
        let vl = &self.vl;
        let named = self.vl_named_values();
        let methods = self
            .cfg
            .int
            .rt
            .is_none()
            .then(|| self.inline_site().methods(None));

        return quote! {
            impl #vl {
                #named
                #methods
            }
        };
    }

    /// The method table's inline instance: the value type's own functions
    /// on its repr, through its private iterators.
    fn inline_site(&self) -> FlagSite {
        let ty = &self.ty;
        let el = &self.el;
        let raw = &self.raw;
        let known = known();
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
            known: quote! { #known },
            zero: quote! { 0 },
            iter_flags: quote! { __IterFlags },
            iter_values: quote! { __IterValues },
            items: quote! { #ty::iter() },
            ops: BitOps { int: None },
        };
    }

    /// One `const` per variant, named like it.
    fn vl_named_values(&self) -> TokenStream {
        let ty = &self.ty;
        let el = &self.el;
        let or_panic = self.vl_or_panic();
        let mut values = TokenStream::new();
        for it in &self.items {
            quote_into! { &mut values =>
                #[allow(non_upper_case_globals)]
                pub const #it: Self = #or_panic(#ty::#it as #el);
            };
        }
        return values;
    }

    /// The value type's carrier as an expression path: its integral core,
    /// and so its carrier, is this expansion's, whether or not it declares
    /// the value type.
    fn vl_items(&self) -> TokenStream {
        let name = Names::<IntegralName>::default()
            .resolve(self.vl.clone())
            .get(IntegralName::Items);
        return path_of(&name, &syn::Generics::default());
    }

    /// The value type's `or_panic`, on its carrier.
    fn vl_or_panic(&self) -> TokenStream {
        let items = self.vl_items();
        let or_panic = Names::<IntegralName>::default()
            .resolve(self.vl.clone())
            .get(IntegralName::OrPanic);
        return quote! { #items::#or_panic };
    }

    /// With validation, one `const _` per variant, at the variant, that
    /// evaluates its constant: `cargo check` then rejects a flag the nested
    /// validation excludes.
    fn vl_checked_values(&self) -> TokenStream {
        if !self.cfg.int.validation.has_validation() {
            return TokenStream::new();
        }
        let vl = &self.vl;
        return self
            .items
            .iter()
            .map(|it| quote_spanned! { it.span()=> const _: #vl = #vl::#it; })
            .collect();
    }

    /// `KNOWN`, the variants' union as raw bits: every mask reads it.
    fn known_const(&self) -> TokenStream {
        let el = &self.el;
        let known = known();
        let all_bits = self.all_bits();
        return quote! {
            const #known: #el = #all_bits;
        };
    }

    /// The value type's storage.
    fn vl_storage(&self) -> integral::storage::StoragePlan {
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
            .storage_expression(quote! { __bits }, &unstorable);
        return quote! { #constructor(#storage) };
    }

    /// `from_bits_retain`'s body: `try_make`-or-panic with validation,
    /// the carrier's `or_panic(bits)` without.
    fn vl_from_bits_body(&self) -> TokenStream {
        if !self.cfg.int.validation.has_validation() {
            let or_panic = self.vl_or_panic();
            return quote! { #or_panic(__bits) };
        }

        return zz::unwrap_or_panic(
            quote! { Self::try_make(__bits) },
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

    /// The body of a `Display` for flag bits: the names of the flags the bits
    /// hold joined by ` | `, then the remaining bits in hexadecimal; under
    /// `rt`, `rt::flags::format`. Shared by `Display for #vl`
    /// (`self.bits()`) and `SerdeFlagValue` (`self.0.bits()`).
    fn flag_format_body(
        &self,
        bits: TokenStream,
    ) -> TokenStream {
        let ty = &self.ty;
        if let Some(rt) = self.cfg.int.rt.as_ref() {
            let flags = rt.item("flags");
            return quote! {
                return #flags::format::<#ty>(#bits, __formatter);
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
    /// `SerdeFlagValueVisitor::visit_str`; `fail` builds the error of a
    /// failure: `Syntax` where the text is no names and bits, `Value` where
    /// the nested validation rejects them. The body ends by validating
    /// `bits`: `ok`, else that error.
    fn flag_parse_body(
        &self,
        validation: &zz::Validation,
        fail: impl Fn(Failure) -> TokenStream,
        ok: TokenStream,
    ) -> TokenStream {
        let ty = &self.ty;
        let el = &self.el;
        let unsigned = &self.unsigned;
        let parsed = validation.construct(
            zz::Check::Validate,
            zz::OnInvalid::Err(fail(Failure::Value)),
            ok,
        );
        let parts = match self.cfg.int.rt.as_ref() {
            Some(rt) => {
                let flags = rt.item("flags");
                let rejected = fail(Failure::Syntax);
                quote! {
                    let __bits = match #flags::parse::<#ty>(__source) {
                        ::core::result::Result::Ok(__bits @ _) => __bits,
                        ::core::result::Result::Err(_) => {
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
                |_| fail(Failure::Syntax),
                |hex, invalid| {
                    return quote! {
                        match <#unsigned>::from_str_radix(#hex, 16) {
                            ::core::result::Result::Ok(__value @ _) => {
                                __value as #el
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
            let __source = __source.trim();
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
                #[inline(always)]
                fn fmt(
                    &self,
                    __formatter: &mut ::core::fmt::Formatter<'_>,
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

                #[inline(always)]
                fn from_str(
                    __source: &::core::primitive::str,
                ) -> ::core::result::Result<Self, Self::Err> {
                    return Self::from_name(__source.trim()).ok_or(());
                }
            }

            impl ::core::str::FromStr for #vl {
                type Err = #error;

                #[inline(always)]
                fn from_str(
                    __source: &::core::primitive::str,
                ) -> ::core::result::Result<Self, Self::Err> {
                    #body
                }
            }
        };
        let parse_error = self.parse_error.as_ref().map(|name| {
            let error = zz::unit_parse_error(
                name,
                &self.value_vis,
                vl,
                &self.messages,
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
        let (bodies, helpers) = match self.cfg.int.rt.as_ref() {
            Some(rt) => (self.rt_serde_bodies(rt, repr), TokenStream::new()),
            None => {
                let flag_value = self.serde_flag_value();
                let visitors = self.serde_visitors(validation);
                (
                    [
                        self.serde_ty_bodies(repr),
                        self.serde_vl_bodies(repr, validation),
                    ],
                    quote! {
                        #flag_value
                        #visitors
                    },
                )
            }
        };
        let [
            (ty_serialized, ty_deserialized),
            (vl_serialized, vl_deserialized),
        ] = bodies;
        let ty_impls =
            zz::serde_impls(&self.ty, &ty_serialized, Some(&ty_deserialized));
        let vl_impls =
            zz::serde_impls(&self.vl, &vl_serialized, Some(&vl_deserialized));

        return quote! {
            #helpers
            #ty_impls
            #vl_impls
        };
    }

    /// Under `rt`, the bodies of `serialize` and `deserialize` for the enum
    /// and the value type: `rt::serde` with the representation `repr`.
    fn rt_serde_bodies(
        &self,
        rt: &Rt,
        repr: SerdeRepr,
    ) -> [(TokenStream, TokenStream); 2] {
        let serde = rt.item("serde");
        let variant = repr.variant();
        let repr = quote! { #serde::FlagRepr::#variant };
        return [
            (quote! { serialize_flag }, quote! { deserialize_flag }),
            (quote! { serialize_flags }, quote! { deserialize_flags }),
        ]
        .map(|(serialize, deserialize)| {
            return (
                quote! { return #serde::#serialize(self, __serializer, #repr); },
                quote! { return #serde::#deserialize(__deserializer, #repr); },
            );
        });
    }

    /// `SerdeFlagValue`: a value type's names, through `Display`.
    fn serde_flag_value(&self) -> TokenStream {
        let vl = &self.vl;
        let body = self.flag_format_body(quote! { self.0.bits() });

        return quote! {
            struct __SerdeFlagValue(#vl);

            impl ::core::fmt::Display for __SerdeFlagValue {
                #[inline(always)]
                fn fmt(
                    &self,
                    __formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    #body
                }
            }
        };
    }

    /// `SerdeFlagVisitor` (a flag by name) and `SerdeFlagValueVisitor` (a
    /// value by names and hexadecimal bits). A rejection appends the text
    /// it read to the enum's `FlagName` message, or to the value type's
    /// `Syntax` or `Value` message.
    fn serde_visitors(
        &self,
        validation: &zz::Validation,
    ) -> TokenStream {
        let ty = &self.ty;
        let vl = &self.vl;
        let body = self.flag_parse_body(
            validation,
            |failure| {
                let head = self.messages.head(failure);
                return quote! {
                    __E::custom(::core::format_args!("{}{}", #head, __source))
                };
            },
            self.vl_of_bits(quote! { #vl }),
        );
        let unknown = self.enum_messages.head(Failure::FlagName);

        return quote! {
            struct __SerdeFlagVisitor;

            impl<'__de> ::serde::de::Visitor<'__de> for __SerdeFlagVisitor {
                type Value = #ty;

                #[inline(always)]
                fn expecting(
                    &self,
                    __formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return __formatter.write_str(#SERDE_FLAG_EXPECTED);
                }

                #[inline(always)]
                fn visit_str<__E>(
                    self,
                    __value: &::core::primitive::str,
                ) -> ::core::result::Result<Self::Value, __E>
                where
                    __E: ::serde::de::Error,
                {
                    return #ty::from_name(__value).ok_or_else(|| {
                        __E::custom(::core::format_args!(
                            "{}{}",
                            #unknown,
                            __value,
                        ))
                    });
                }
            }

            struct __SerdeFlagValueVisitor;

            impl<'__de> ::serde::de::Visitor<'__de> for __SerdeFlagValueVisitor {
                type Value = #vl;

                #[inline(always)]
                fn expecting(
                    &self,
                    __formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return __formatter.write_str(
                        #SERDE_FLAGS_EXPECTED,
                    );
                }

                #[inline(always)]
                fn visit_str<__E>(
                    self,
                    __source: &::core::primitive::str,
                ) -> ::core::result::Result<Self::Value, __E>
                where
                    __E: ::serde::de::Error,
                {
                    #body
                }
            }
        };
    }

    /// The bodies of `serialize` and `deserialize` for the enum: its name
    /// or its raw value.
    fn serde_ty_bodies(
        &self,
        repr: SerdeRepr,
    ) -> (TokenStream, TokenStream) {
        let el = &self.el;
        let undeclared = self.enum_messages.head(Failure::FlagValue);
        let serialize_as_name =
            repr.names(quote! { __serializer.is_human_readable() });
        let deserialize_as_name =
            repr.names(quote! { __deserializer.is_human_readable() });
        let serialized = quote! {
            if #serialize_as_name {
                return __serializer.serialize_str(self.name());
            }
            return <#el as ::serde::Serialize>::serialize(
                &self.raw(),
                __serializer,
            );
        };
        let deserialized = quote! {
            if #deserialize_as_name {
                return __deserializer.deserialize_str(__SerdeFlagVisitor);
            }

            let __bits =
                <#el as ::serde::Deserialize<'__de>>::deserialize(
                    __deserializer,
                )?;
            let __items = Self::items();
            let mut __index = 0;
            while __index < __items.len() {
                let __flag = __items[__index];
                if __flag.raw() == __bits {
                    return ::core::result::Result::Ok(__flag);
                }
                __index += 1;
            }
            return ::core::result::Result::Err(
                <__D::Error as ::serde::de::Error>::custom(
                    ::core::format_args!(
                        "{}{}",
                        #undeclared,
                        __bits,
                    ),
                ),
            );
        };
        return (serialized, deserialized);
    }

    /// The bodies of `serialize` and `deserialize` for the value type: its
    /// names or its bits.
    fn serde_vl_bodies(
        &self,
        repr: SerdeRepr,
        validation: &zz::Validation,
    ) -> (TokenStream, TokenStream) {
        let el = &self.el;
        let serialize_as_name =
            repr.names(quote! { __serializer.is_human_readable() });
        let deserialize_as_name =
            repr.names(quote! { __deserializer.is_human_readable() });
        let head = self.messages.head(Failure::Value);
        let deserialized = validation.construct(
            zz::Check::Validate,
            zz::OnInvalid::Err(quote! {
                <__D::Error as ::serde::de::Error>::custom(
                    ::core::format_args!("{}{}", #head, __bits),
                )
            }),
            self.vl_of_bits(quote! { Self }),
        );
        let serialized = quote! {
            if #serialize_as_name {
                return __serializer.collect_str(&__SerdeFlagValue(*self));
            }
            return <#el as ::serde::Serialize>::serialize(
                &self.bits(),
                __serializer,
            );
        };
        let deserialized = quote! {
            if #deserialize_as_name {
                return __deserializer.deserialize_str(
                    __SerdeFlagValueVisitor,
                );
            }

            let __bits =
                <#el as ::serde::Deserialize<'__de>>::deserialize(
                    __deserializer,
                )?;
            #deserialized
        };
        return (serialized, deserialized);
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
                fn from(__flag: #ty) -> Self {
                    return __flag.into_value();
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
        if self.cfg.int.rt.as_ref().is_some() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let vl = &self.vl;
        let delegates = self.enum_site().delegates();

        return quote! {
            impl #ty {
                #delegates

                #[inline(always)]
                pub fn iter_defined_names(
                ) -> impl ::core::iter::Iterator<Item = (&'static ::core::primitive::str, #vl)> {
                    return #vl::iter_defined_names();
                }
            }
        };
    }

    /// The enum's functions that build its value type, inline.
    fn enum_site(&self) -> EnumSite {
        let (vl, el) = (&self.vl, &self.el);
        let known = known();
        return EnumSite {
            visibility: Some(quote! { pub }),
            konst: self.konst.value.clone(),
            track_caller: self.track_retain(),
            docs: false,
            value: quote! { #vl },
            output: quote! { #vl },
            raw: quote! { #el },
            all: quote! { return #vl::from_bits_retain(#known); },
            all_unknown: quote! { #vl::from_bits_retain(!#known) },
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
                let name = it.unraw().to_string();
                return quote! { #ty::#it => #name, };
            })
            .vec();

        let from_name_arms = self
            .items
            .iter()
            .map(|it| {
                let name = it.unraw().to_string();
                return quote! {
                    #name => ::core::option::Option::Some(#ty::#it),
                };
            })
            .vec();

        let item_items = self.items.iter().map(|it| quote! { #ty::#it }).vec();

        return quote! {
            #must_use
            #[inline(always)]
            #visibility #konst fn name(self) -> &'static ::core::primitive::str {
                return match self {
                    #(#name_arms)*
                };
            }

            #must_use
            #[inline(always)]
            #visibility #konst fn items() -> &'static [Self] {
                const ITEMS: &'static [#ty] = &[#(#item_items),*];

                return ITEMS;
            }

            #must_use
            #[inline(always)]
            #visibility #from_konst fn from_name(
                __name: &::core::primitive::str,
            ) -> ::core::option::Option<Self> {
                return match __name {
                    #(#from_name_arms)*

                    _ => ::core::option::Option::None,
                };
            }

            #must_use
            #[inline(always)]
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
        if self.cfg.int.rt.as_ref().is_some() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let vl = &self.vl;
        let konst = &self.konst.value;
        let iterator_konst = &self.konst.iterator;
        let track_caller = self.track_retain();
        let known = known();
        let required = self.ty_required(
            Some(quote! { pub }),
            konst.as_ref(),
            self.konst.conversion.as_ref(),
            Some(quote! { #[must_use] }),
        );
        let site = self.enum_site();
        let (all, inserted) = (site.all(), site.inserted());

        return quote! {
            impl #ty {
                #required

                #[must_use]
                #[inline(always)]
                #track_caller
                pub #konst fn into_value(self) -> #vl {
                    return #vl::from_bits_retain(self.raw());
                }

                #all

                #[inline(always)]
                pub #iterator_konst fn iter(
                ) -> impl ::core::iter::Iterator<Item = Self> {
                    return __IterItems { index: 0 };
                }

                #[inline(always)]
                pub #iterator_konst fn iter_values(
                ) -> impl ::core::iter::Iterator<Item = #vl> {
                    return __IterValues {
                        source: #known,
                        remaining: #known,
                        index: 0,
                    };
                }

                #inserted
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
                    __f: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return ::core::fmt::Display::fmt(self.name(), __f);
                }
            }
        });
    }

    /// The enum's binary operators whose `math_*` flag is on, in `OPS`
    /// order, each through the value type.
    fn ty_operator_impls(&self) -> TokenStream {
        let flags = &self.cfg.int.flags;
        let mut impls = TokenStream::new();
        for op in OPS
            .iter()
            .filter(|op| flags.has(IntegralFlag::of_op(op.op)))
        {
            match op.kind {
                OpKind::Bitwise => self.ty_bit_operator_impl(op, &mut impls),
                OpKind::Shift => self.ty_shift_impl(op, &mut impls),
                OpKind::Arith | OpKind::Unary => {}
            }
        }
        return impls;
    }

    /// `Shl<u32>` or `Shr<u32>` for the enum, through the value type.
    fn ty_shift_impl(
        &self,
        op: &OpSpec,
        out: &mut TokenStream,
    ) {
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
            || integral::compute::arithmetic_panics(arithmetic, op);
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(panics, Output::Unmarked);
        quote_into! { out =>
            #konst impl ::core::ops::#operator<::core::primitive::u32> for #ty {
                type Output = #value;

                #[inline(always)]
                #track_caller
                fn #method(self, __rhs: ::core::primitive::u32) -> Self::Output {
                    return self.into_value() #symbol __rhs;
                }
            }
        };
    }

    /// `BitAnd`, `BitOr` or `BitXor` for the enum: any `FlagBit` friend on
    /// the right, combined with the variant's bits and validated once, on
    /// the result, as the value type's operators do.
    fn ty_bit_operator_impl(
        &self,
        op: &OpSpec,
        out: &mut TokenStream,
    ) {
        let ty = &self.ty;
        let value = &self.vl;
        let (seal, bit_capability, conversion) = match self.root_runtime() {
            Some(runtime) => {
                let seal = runtime.path("Seal", value);
                (
                    seal.clone(),
                    runtime.path("Bit", value),
                    quote! { <__T as #seal>::conversion },
                )
            }
            None => {
                let seal = self.names.get(BitflagName::SealTrait);
                let fn_conv = &self.fn_conv;
                let bit = self.names.get(BitflagName::BitTrait);
                (
                    quote! { #seal },
                    quote! { #bit },
                    quote! { #seal::#fn_conv },
                )
            }
        };
        let is_konst = self.cfg.int.konst_for(&op.konsts());
        let konst = Konst::konst(is_konst);
        let bounds = Konst::bound(is_konst, seal);
        let operator = format_ident!("{}", op.trait_name);
        let method = format_ident!("{}", op.method);
        let symbol = op.token();
        let track_caller = self.track_retain();
        quote_into! { out =>
            #konst impl<__T> ::core::ops::#operator<__T> for #ty
            where
                __T: #bit_capability + #bounds,
            {
                type Output = #value;

                #[inline(always)]
                #track_caller
                fn #method(self, __rhs: __T) -> Self::Output {
                    let __rhs = #conversion(__rhs);
                    return #value::from_bits_retain(self.raw() #symbol __rhs);
                }
            }
        };
    }

    /// `PartialEq<#vl>` and `PartialOrd<#vl>` for the enum, and its mirror
    /// `PartialEq<#ty>` for the value.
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
                    fn eq(&self, __rhs: &#value) -> ::core::primitive::bool {
                        return self.raw() == __rhs.raw();
                    }
                }

                #konst impl ::core::cmp::PartialEq<#ty> for #value {
                    #[inline(always)]
                    fn eq(&self, __rhs: &#ty) -> ::core::primitive::bool {
                        return self.raw() == __rhs.raw();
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
                        __rhs: &#value,
                    ) -> ::core::option::Option<::core::cmp::Ordering> {
                        return self.raw().partial_cmp(&__rhs.raw());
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
        if self.cfg.int.rt.as_ref().is_some() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let vl = &self.vl;
        let el = &self.el;
        let konst = &self.konst.iterator;
        let track_caller = self.track_retain();
        let ops = BitOps { int: None };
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
                &quote! { 0 },
                &ops,
                track_caller.as_ref(),
            );
        });

        return quote! {
            struct __IterItems {
                index: ::core::primitive::usize,
            }

            #konst impl ::core::iter::Iterator for __IterItems {
                type Item = #ty;

                #items
            }

            struct __IterFlags {
                source: #el,
                remaining: #el,
                index: ::core::primitive::usize,
            }

            #konst impl ::core::iter::Iterator for __IterFlags {
                type Item = #ty;

                #flags
            }

            struct __IterValues {
                source: #el,
                remaining: #el,
                index: ::core::primitive::usize,
            }

            #konst impl ::core::iter::Iterator for __IterValues {
                type Item = #vl;

                #values
            }
        };
    }

    /// Under `rt`, the runtime's traits for the enum (`FlagEnum`, whose
    /// required items are the inline enum's and its failure messages, and
    /// `FlagEnumNonConst`) and for the value type (`FlagSet`, whose `ALL`
    /// is `KNOWN`, and `FlagSetNonConst`); the value type's integral impls
    /// bring `Typekin`. `FlagEnum` and `FlagSet` are `const impl` by
    /// `konst_rt`.
    fn make_rt_flags(&self) -> TokenStream {
        let Some(rt) = self.cfg.int.rt.as_ref()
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
        let failures = ENUM_FAILURES.iter().map(|it| {
            let name = format_ident!("{}", it.name);
            let message = self.enum_messages.panic(it.failure);
            return quote! { const #name: &'static ::core::primitive::str = #message; };
        });
        let known = known();
        return quote! {
            #konst impl #flag_enum for #ty {
                type Value = #vl;

                #required

                #(#failures)*
            }

            impl #flag_enum_non_const for #ty {}

            #konst impl #flag_set for #vl {
                type Flag = #ty;

                const ALL: #el = #known;
            }

            impl #flag_set_non_const for #vl {}
        };
    }

    /// Under `rt`, the runtime's flag traits in scope for the generated
    /// code, which calls their methods.
    fn rt_imports(&self) -> TokenStream {
        let Some(rt) = self.cfg.int.rt.as_ref()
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
        let runtime = self.root_runtime();
        // The runtime's traits name a `Typekin` target: the value type the
        // friends convert into.
        let target = match &runtime {
            Some(_) => &self.vl,
            None => &self.ty,
        };

        return crate::zmachinery::zz_friend::emit_protocol(Protocol {
            target: quote! { #target },
            generics: syn::Generics::default(),
            relation,
            seal: self.names.get(BitflagName::SealTrait),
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
            runtime,
        })
        .tokens;
    }

    /// The root protocol under `with = rt`: the runtime's traits for the
    /// value type, under the root's own token, apart from the value type's
    /// (ADR 0038).
    fn root_runtime(&self) -> Option<RuntimeProtocol> {
        return self.cfg.int.rt.clone().map(|rt| {
            return RuntimeProtocol {
                rt,
                token: self.names.get(BitflagName::Token),
            };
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
            .collect::<Vec<_>>();
        let relation = &self.el;
        let conversion = match &friend.conv {
            Some(conv) => {
                let conv = anchor_path(conv);
                quote! {
                    return #conv(self);
                }
            }
            None => quote! {
                let __relation: #relation = self.into();
                return __relation;
            },
        };

        let ty = friend.ty_tokens();
        return ProtocolFriend {
            ty: syn::parse_quote! { #ty },
            capabilities,
            conversion: Some(conversion),
            conversion_panics: false,
            seal_cfg: TokenStream::new(),
            capability_cfgs: Default::default(),
            doc: None,
            make_with: None,
            try_make_with: TryMakeWith::Target,
            make_panics: false,
            try_make_panics: false,
            rescale: None,
            narrow: None,
        };
    }
}

/// `KNOWN`, the private constant of the variants' union in the lint scope
/// (`Maker::known_const`).
fn known() -> Ident {
    return format_ident!("KNOWN");
}

/// `core_bits`'s `BITS`, which `integral::forward` publishes on the value
/// type beside the variants' constants.
const CORE_BITS_BITS: &str = "BITS";

// =============================================================================

pub(crate) struct Cfg {
    pub(crate) friends: BTreeSet<Friend>,
    pub(crate) bit: BitFlags,
    /// `serde = ...`; `None`: no bitflag serde impls.
    serde: Option<SerdeRepr>,
    pub(crate) int: Box<integral::cfg::Cfg>,
    pub(crate) tree: Option<marker_tree::Cfg>,
    repr: Option<N>,
    /// `konst`, `unsafe_code`, `noun`, `message`, and `rt_path`, forwarded
    /// to the value type.
    wide: WrapperWide,
    settings: FlagSettings<BitFlag>,
    /// `value_name = Ident`: the value type's name.
    value_name: Option<Ident>,
    pub(crate) hide_in: HideIn,
    /// The attribute's identifiers as written ([`HideCfg::written`]).
    written: Written,
}

impl std::fmt::Debug for Cfg {
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.debug_struct("BitflagCfg").finish_non_exhaustive();
    }
}

impl HideCfg for Cfg {
    fn hide_in(&self) -> &HideIn {
        return &self.hide_in;
    }

    fn human_readable(&self) -> bool {
        return self.bit.has(BitFlag::HumanReadable);
    }

    fn written(&self) -> &Written {
        return &self.written;
    }
}

impl Parse for Cfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut this = Self {
            friends: Default::default(),
            bit: BitFlags::default(),
            serde: None,
            int: Box::new(integral::cfg::Cfg::without_konst()),
            tree: None,
            repr: None,
            wide: WrapperWide::default(),
            settings: FlagSettings::default(),
            value_name: None,
            hide_in: Default::default(),
            written: Written::of(input),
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

        this.reject_nested_serde()?;

        this.int.wide.embed(&this.wide);
        // Named values are `const` items built through `or_panic`, so the
        // callbacks run in constants whatever `konst` says.
        if this.wide.konst == Konst::Read
            && let Some(callback) = this.int.validation.callbacks.first()
        {
            return callback.fail(
                "the flags are constants validated by the `valid` callbacks, \
                which must be `const fn` under every `konst`; `konst = read` \
                makes nothing more possible here: write `konst = stable`",
            );
        }
        this.int.const_validation_required = true;
        // The nested integral emits into the root's module, hidden or not.
        this.int.hide_in = this.hide_in.clone();
        // The root's `rt` and `rt_path` are the value type's.
        this.int
            .embed_rt(this.bit.has(BitFlag::Rt), this.wide.rt_path.take())?;

        return Ok(this);
    }
}

impl Cfg {
    /// A nested `with = serde` beside the root's `serde = ...` would be
    /// replaced by it; the root key alone serializes the value type.
    fn reject_nested_serde(&self) -> syn::Result<()> {
        if self.serde.is_none() {
            return Ok(());
        }
        return match self.int.explicit_flag(IntegralFlag::Serde) {
            Some((true, span)) => span.fail(
                "the bitflag root's `serde = ...` already serializes the \
                value type; remove `serde` from integral = [..]",
            ),
            _ => Ok(()),
        };
    }

    fn parse_attr(
        &mut self,
        attr: Key,
        rest: ParseStream,
    ) -> syn::Result<bool> {
        match attr {
            Key::Konst
            | Key::UnsafeCode
            | Key::Noun
            | Key::Message
            | Key::RtPath => return self.wide.parse_attr(attr, rest),
            Key::Repr => {
                let repr: Ident = rest.parse()?;
                self.repr = N::of(&repr.to_string());
                if self.repr.is_none() {
                    return repr.fail("repr must be a Rust numeric type");
                }
            }
            Key::With => self.settings.parse(rest, true)?,
            Key::Without => self.settings.parse(rest, false)?,
            Key::Friend => self.friends = BITFLAG_ROOT.parse_list(rest)?,
            Key::Tree => {
                self.tree = Some(marker_tree::Cfg::parse_attribute(rest)?);
            }
            Key::Serde => self.serde = Some(zz::parse_choice(rest)?),
            Key::Integral => {
                let content;
                let _ = bracketed!(content in rest);
                *self.int = parse_integral(&content)?;
            }
            Key::ValueName => self.value_name = Some(rest.parse()?),
            _ => return Ok(false),
        };

        return Ok(true);
    }
}

/// The nested `integral = [..]` configuration (also `[]` when absent): the
/// default profile, resolved, without `produce`,
/// `storage = narrow | pattern`, `Neg`, `+ - * / %`, or the conversions to
/// `f32` and `f64`. `Maker::ekran` rejects a domain that excludes zero once
/// the domain is resolved.
fn parse_integral(content: ParseStream) -> syn::Result<integral::cfg::Cfg> {
    let mut int = integral::cfg::Cfg::parse_with_konst_unresolved(content)?;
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
    for flag in [
        IntegralFlag::Clone,
        IntegralFlag::Copy,
    ] {
        if let Some((_, span)) = int.explicit_flag(flag) {
            return span
                .fail("bitflag value types are always `Clone` and `Copy`");
        }
    }
    int.resolve()?;
    match int.wide.storage {
        Some((Storage::Narrow, span)) => {
            return span.fail(
                "bitflag value types keep the enum's representation; remove \
                `storage = narrow`",
            );
        }
        Some((Storage::Pattern, span)) => {
            return span.fail(
                "bitflag value types derive `Clone` and `PartialEq`, which a \
                pattern-type field does not support; remove \
                `storage = pattern`",
            );
        }
        _ => {}
    }
    if let Some((true, span)) = int.explicit_flag(IntegralFlag::Rt) {
        return span
            .fail("`rt` belongs on the bitflag root, not in integral = [..]");
    }
    if let Some((_, span)) = int.explicit_flag(IntegralFlag::HumanReadable) {
        return span.fail(
            "`human_readable` belongs on the bitflag root, not in integral = \
            [..]",
        );
    }
    // A set of flags is no number: no `+ - * / %` (their assignments follow
    // them) and no conversions to `f32` and `f64`; shifts stay (ADR 0028).
    int.deny_flags(NOT_A_NUMBER, |flag| {
        let name = flag.name();
        return format!(
            "bitflag value types have no `{name}`; a set of flags is no number"
        );
    });
    // Two's-complement negation means nothing for a set of flags; its
    // complement is `!` (ADR 0028).
    int.deny_flags(IntegralFlag::NEG, |flag| {
        let name = flag.name();
        return format!(
            "bitflag value types have no `{name}`; the complement of a set \
            of flags is `!`"
        );
    });
    // A set of flags has bits, not a magnitude: of the `core_*` groups it
    // keeps `core_bits`.
    int.deny_flags(
        &[
            IntegralFlag::CoreBytes,
            IntegralFlag::CoreMath,
            IntegralFlag::CoreWrapping,
            IntegralFlag::CoreSaturating,
            IntegralFlag::CoreOverflowing,
            IntegralFlag::CoreStrict,
            IntegralFlag::CoreAscii,
        ],
        |flag| {
            let name = flag.name();
            return format!(
                "bitflag value types have no `{name}`; a set of flags keeps \
                only `core_bits`"
            );
        },
    );
    return Ok(int);
}

/// What the value type drops beside `Neg`: `parse_integral`.
const NOT_A_NUMBER: &[IntegralFlag] = &[
    IntegralFlag::MathAdd,
    IntegralFlag::MathSub,
    IntegralFlag::MathMul,
    IntegralFlag::MathDiv,
    IntegralFlag::MathRem,
    IntegralFlag::IntoFloat,
];

// =============================================================================

/// A name bitflag generates.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum BitflagName {
    /// `__FlagSeal`: the root friend protocol's seal.
    SealTrait,
    /// `__FlagBit`: the root friend capability for the enum's bit operators.
    BitTrait,
    /// `conv_{snake}`: the seal's conversion.
    Conversion,
    /// `__FlagToken`: the root protocol's seal under `with = rt` (ADR 0038).
    Token,
    /// `{Enum}Value`: the value type; `value_name` chooses it.
    Value,
    /// `{Enum}Items`: the enum's carrier, beside it (ADR 0026).
    Items,
    /// `__TYPEKIN`: the enum's handle.
    Handle,
}

impl NameKey for BitflagName {
    type Owner = Ident;

    fn default_name(
        self,
        owner: &Ident,
    ) -> String {
        return match self {
            Self::SealTrait => "__FlagSeal".to_string(),
            Self::Token => "__FlagToken".to_string(),
            Self::BitTrait => format!("__{}", Capability::Bit.flag_ident()),
            Self::Conversion => {
                format!("conv_{}", zz_runner::snake_case_of(&owner.to_string()))
            }
            Self::Value => format!("{}Value", owner.unraw()),
            Self::Items => items_name(&owner.unraw().to_string()),
            Self::Handle => HANDLE.to_string(),
        };
    }

    fn default_span(
        self,
        owner: &Ident,
    ) -> Span {
        return match self {
            Self::Value => owner.span(),
            Self::SealTrait
            | Self::BitTrait
            | Self::Conversion
            | Self::Token
            | Self::Items
            | Self::Handle => Span::call_site(),
        };
    }
}

pub(crate) type BitFlags = Flags<BitFlag>;

/// A bitflag `with`/`without` flag.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum BitFlag {
    Hash,
    Debug,
    MakeValue,
    Display,
    HumanReadable,
    Rt,
}

impl Flag for BitFlag {
    const ROWS: &'static [FlagRow<Self>] = &[
        FlagRow::on(Self::Hash, "hash"),
        FlagRow::on(Self::Debug, "debug"),
        FlagRow::on(Self::MakeValue, "make_value"),
        FlagRow::off(Self::Display, "display"),
        FlagRow::off(Self::HumanReadable, "human_readable"),
        FlagRow::off(Self::Rt, "rt"),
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
