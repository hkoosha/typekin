//! Writes the code of a bitflag.
//!
//! ```text
//! #[typekin::bitflag(repr = u8)]
//! enum Perm { Read = 1, Write = 2 }
//! ```
//!
//! This becomes two types:
//!
//! - **The enum** `Perm`: a single flag. It gets methods such as `name()` and
//!   `items()`, and operators such as `|`.
//! - **The value type** `PermValue(u8)`: any set of flags, for example
//!   `Perm::Read | Perm::Write`. It can also hold bits that belong to no flag.
//!
//! The value type is an integer type, so `numeric` writes most of it. This
//! file adds what is special for flags: a constant for each flag, the methods
//! in `methods.rs`, the text form (`Read | Write`), Serde and the iterators.

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use quote::{
    ToTokens as _,
    format_ident,
    quote,
    quote_spanned,
};
use syn::ext::IdentExt as _;
use syn::spanned::Spanned;
use syn::{
    Fields,
    ItemEnum,
    Visibility,
    parse_quote,
};

use crate::machinery::carrier::{
    Carrier,
    path_of,
};
use crate::machinery::facet::base::facet_item;
use crate::machinery::flags::{
    Flags,
    Group,
};
use crate::machinery::friend::{
    Capability,
    FacetProtocol,
    Friend,
    Protocol,
    ProtocolFriend,
    TryMakeWith,
    emit_protocol,
    upsert_friend,
};
use crate::machinery::hide::{
    Envelope,
    anchor_expr,
    anchor_path,
};
use crate::machinery::lib as zz;
use crate::machinery::lib::{
    Failure,
    FnAttrs,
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
use crate::machinery::names::{
    ItemName,
    Names,
    ResolvedNames,
    generated,
};
use crate::machinery::runner::{
    MkErr,
    ToCollection,
};
use crate::machinery::values::{
    N,
    Num,
    OPS,
    OpKind,
    OpSpec,
};
use crate::typ::bitflag::cfg::{
    BitFlag,
    BitflagName,
    Cfg,
};
use crate::typ::bitflag::methods::{
    BitOps,
    ENUM_FAILURES,
    EnumSite,
    FlagSite,
};
use crate::typ::numeric;
use crate::typ::numeric::cfg::Storage;
use crate::typ::numeric::flags::{
    NumericFlag,
    NumericName,
};
use crate::typ::numeric::friend_proofs::{
    exact_int,
    int_domain,
    outside_published,
    published_fits,
};
use crate::typ::numeric::storage::StoragePlan;

/// The start: turns the enum and its settings into code.
pub(crate) fn ekran(
    attr: Box<Cfg>,
    mut item: ItemEnum,
) -> syn::Result<TokenStream> {
    let attributes = derive_attributes(&attr);

    zz::check_attributes(&item, &zz::LINT_ATTRIBUTES, &ITEM_ATTRS, attr.bit)?;
    let Some(repr) = attr.repr
    else {
        return item.span().fail("bitflag requires `repr = <integer type>`");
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
    // The value type is as visible as the enum. Its functions use the enum, so
    // it can't be more visible.
    let maker = Maker::new(ty, repr, attr, items, envelope.beside());
    if makes_value {
        envelope.export(outer.clone(), maker.names.item(BitflagName::Value))?;
    }
    envelope.carrier(maker.vl_name(NumericName::Items))?;
    let _taken = envelope.taken();
    let (stream, error_names) = maker.ekran(&envelope)?;
    for name in error_names {
        envelope.export(outer.clone(), name)?;
    }

    return Ok(envelope.finish(
        quote! { #attributes #repr_attr },
        item,
        stream,
    ));
}

/// The derives of the enum. It is always `Copy`.
fn derive_attributes(cfg: &Cfg) -> TokenStream {
    let derive_clone = cfg.wide.konst.derive_clone();
    let derive_comparison = Konst::derive_when(
        cfg.int.konst_for(&[Konsts::Comparison]),
        quote! {
            ::core::cmp::Eq,
            ::core::cmp::PartialEq,
            ::core::cmp::Ord,
            ::core::cmp::PartialOrd
        },
    );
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

/// Stops the build if a flag has fields, as in `Read(u8)`.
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

/// Derives that you can write yourself, and the flag that turns off ours. All
/// others are always generated.
const ITEM_ATTRS: [(zz::StdTrait, BitFlag); 2] = [
    (zz::StdTrait::Debug, BitFlag::Debug),
    (zz::StdTrait::Hash, BitFlag::Hash),
];

/// The parts of the value type that are written here and not by `numeric`, for
/// example because they use the names of the flags.
struct OwnParts {
    /// Whether there is `Display`. It can be turned on for the bitflag or in
    /// `integral = […]`.
    display: bool,
    /// Whether there is `FromStr`, for both types.
    from_str: bool,
    /// Whether there is `!`, for both types.
    not: bool,
    /// Whether there is `Serialize` and `Deserialize`, if the bitflag has
    /// `serde = …`.
    serialize: bool,
    deserialize: bool,
}

/// Which functions are `const`. Each field is `const` or nothing.
struct FlagKonst {
    /// The methods of both types.
    value: Option<TokenStream>,
    /// `!flags`.
    not: Option<TokenStream>,
}

impl FlagKonst {
    fn new(int: &numeric::cfg::Cfg) -> Self {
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
        };
    }
}

/// Everything that is needed to write the code.
struct Maker {
    /// The primitive that holds the bits, such as `u8`.
    el: N,
    /// The enum.
    ty: Ident,
    /// The value type.
    vl: Ident,
    cfg: Box<Cfg>,
    /// The flags.
    items: Vec<Ident>,
    names: ResolvedNames<BitflagName>,
    /// The function that returns the bits of the value type.
    raw: TokenStream,
    konst: FlagKonst,
    own: OwnParts,
    /// Error messages about the value type.
    messages: Messages,
    /// Error messages about the enum.
    enum_messages: Messages,
    /// The error type of `FromStr`, if you gave it a name with `error = …`.
    parse_error: Option<Ident>,
    /// How the value type is stored: normally as the primitive.
    storage: StoragePlan,
    /// The visibility of the value type. It is the same as that of the enum.
    value_vis: Visibility,
}

impl Maker {
    /// Prepares names, messages and friends.
    fn new(
        ty: Ident,
        el: N,
        mut cfg: Box<Cfg>,
        items: Vec<Ident>,
        value_vis: Visibility,
    ) -> Self {
        // `value_name` changes the name.
        let mut names = Names::default();
        if let Some(name) = &cfg.value_name {
            names.choose(BitflagName::Value, name.clone());
        }
        let names = names.resolve(ty.clone());
        let vl = names.get(BitflagName::Value);
        let raw = quote! { #vl::raw };
        let own = Self::override_nested(&mut cfg);
        // For error messages: what a text must look like.
        cfg.int.syntax = Some(format!("{} names and hex bits", ty.unraw()));
        let messages = cfg.int.messages(&vl, Num::Int(el));
        let enum_messages = Messages::new(&ty, None, String::new(), None);
        let parse_error = cfg.int.wide.error.named().map(|_| {
            return integral_name(&vl, NumericName::ParseError);
        });
        let mut this = Self {
            raw,
            konst: FlagKonst::new(&cfg.int),
            own,
            messages,
            enum_messages,
            parse_error,
            storage: StoragePlan::primitive(el),
            value_vis,
            vl,
            el,
            ty,
            cfg,
            items,
            names,
        };

        this.fix_friendship();

        return this;
    }

    /// Changes the settings of the value type: what this file writes itself is
    /// turned off there.
    fn override_nested(cfg: &mut Cfg) -> OwnParts {
        let (on, without) = (cfg.int.flags, cfg.int.without);
        // What only the settings of the bitflag turn on must still give way to
        // the `without` of the value type.
        let own = OwnParts {
            display: on.has(NumericFlag::Display)
                || (cfg.bit.has(BitFlag::Display)
                    && !without.has(NumericFlag::Display)),
            from_str: on.has(NumericFlag::FromStr),
            not: on.has(NumericFlag::MathNot),
            serialize: !without.has(NumericFlag::Serialize),
            deserialize: !without.has(NumericFlag::Deserialize),
        };
        // By default the storage is the primitive. There is also no
        // `make_clamped`, because no set of flags is "nearest" to another.
        cfg.int
            .wide
            .storage
            .get_or_insert((Storage::Plain, Span::call_site()));
        let flags = &mut cfg.int.flags;
        for flag in [
            NumericFlag::MathNot,
            NumericFlag::Display,
            NumericFlag::FromStr,
        ] {
            flags.set(flag, false);
        }
        flags.remove(Flags::group(Group::Clamped));
        cfg.int.user_declared = !cfg.bit.has(BitFlag::MakeValue);

        return own;
    }

    /// Makes both types friends of each other, so that `flag | set` and
    /// `set | flag` work.
    fn fix_friendship(&mut self) {
        let ty = &self.ty;
        let vl = &self.vl;

        // `flag | flag`
        upsert_friend(&mut self.cfg.friends, Friend::from(ty), |req| {
            req.capabilities.insert(Capability::Bit.ident());
            req.conv = Some(parse_quote! { #ty::raw });
        });

        // `flag | set`
        upsert_friend(&mut self.cfg.friends, Friend::from(vl), |req| {
            req.capabilities.insert(Capability::Bit.ident());
            req.conv = Some(parse_quote! { #vl::raw });
        });

        // `set | flag`, and a set made of a flag.
        self.cfg.int.add_friend(
            ty,
            [
                Capability::Bit.ident(),
                Capability::Make.ident(),
            ],
            parse_quote! { #ty::raw },
        );
    }

    /// Stops the build if a flag is called `BITS`. The value type already has a
    /// constant with this name.
    fn check_variant_constants(&self) -> syn::Result<()> {
        if self.cfg.int.inherent_bits()
            && let Some(variant) =
                self.items.iter().find(|it| it.unraw() == CORE_BITS_BITS)
        {
            return variant.fail(format!(
                "`core_bits` generates `{}::{CORE_BITS_BITS}`, the name of this \
                variant's constant; rename the variant or write \
                `without = core_bits` in integral = [..]",
                self.vl,
            ));
        }
        return Ok(());
    }

    /// All generated code but the enum itself, and the names of the error types,
    /// which have to be exported if the code is in another module.
    fn ekran(
        mut self,
        envelope: &Envelope,
    ) -> syn::Result<(TokenStream, Vec<ItemName>)> {
        let repr = Num::Int(self.el);
        self.cfg.int.resolve_domain(repr)?;
        let vl = &self.vl;
        self.cfg.int.validation.bind_owner(quote! { #vl });
        // The empty set must be valid.
        if self.cfg.int.validation.domain_excludes_zero() {
            return self.ty.fail("bitflag integral domain must include zero");
        }
        let niche = self.cfg.int.settle_niche_storage(repr)?;
        let hull = self.cfg.int.settle_enum_storage(repr)?;
        if let Some(codes) = niche {
            self.storage = StoragePlan::niche(self.el, codes);
        }
        if let Some(hull) = hull {
            let name = self.vl_name(NumericName::StorageEnum);
            self.storage = StoragePlan::enumerated(self.el, hull, name);
        }
        if self.cfg.int.generates_unsafe(repr) {
            // Lints about `unsafe` point to the name of the enum.
            let span = self.ty.span();
            self.storage = self.storage.clone().unchecked(None, span);
        }
        self.check_variant_constants()?;
        // The check of a value, or a call of `is_valid` if that would be too
        // long (`zz::inlines_validation`).
        let inlined = zz::inlines_validation(
            &self
                .cfg
                .int
                .validation
                .emit(&quote! { bits })
                .to_token_stream(),
        );
        let vl = self.ekran_vl(envelope.is_hidden());
        // This must be written first, because `numeric` takes the settings
        // below.
        let (before, after, parse_error) = {
            let bits = quote! { bits };
            let validation = match inlined {
                true => self.cfg.int.validation.emit(&bits),
                false => {
                    let items = self.vl_items();
                    let is_valid = self.vl_name(NumericName::IsValidFn);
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
            let ty_impl = self.ekran_ty_impl();
            let ty_impls = self.ekran_ty_impls();
            let facet_flags = self.make_facet_flags();
            let facet_imports = self.facet_imports();
            let friends = self.ekran_friendship();
            let vl_display = self.vl_display_impl();
            let (from_str, parse_error) = self.ekran_from_str(&validation);
            let serde_impls = self.ekran_serde();
            let before = quote! {
                #facet_imports

                #known
            };
            let after = quote! {
                #vl_impl

                #checked_values

                #vl_impls

                #ty_impl

                #ty_impls

                #facet_flags

                #friends

                #vl_display

                #from_str

                #serde_impls
            };
            (before, after, parse_error)
        };

        let root = self.ekran_root_carrier();
        let value_vis = self.value_vis.clone();
        let core =
            numeric::maker::ekran_with(self.vl, self.cfg.int, self.storage)?;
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

    /// The helper type of the enum, which holds generated functions (ADR 0013).
    fn ekran_root_carrier(&self) -> TokenStream {
        let ty = &self.ty;
        let carrier = Carrier::new(
            self.names.get(BitflagName::Items),
            ty.clone(),
            syn::Generics::default(),
        );
        return carrier.declaration();
    }

    // ---------------------------------

    /// The value type itself. If you wrote it, only an import if the code is in
    /// another module.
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
        let derive_clone = self.cfg.int.wide.konst.derive_clone();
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

    /// Whether the methods are written into both types. Otherwise they only
    /// come from the traits of the facet crate. On stable, a trait can't have
    /// `const` functions, so there they are written too.
    fn inline_values(&self) -> bool {
        return self.konst.value.is_some()
            && !self.cfg.int.konst_for(&[Konsts::Facet]);
    }

    /// The constants and methods of the value type.
    fn ekran_vl_impl(&self) -> TokenStream {
        let vl = &self.vl;
        let named = self.vl_named_values();
        let methods =
            self.inline_values().then(|| self.inline_site().methods());

        return quote! {
            impl #vl {
                #named
                #methods
            }
        };
    }

    /// How the methods of `methods.rs` look for this type.
    fn inline_site(&self) -> FlagSite {
        let ty = &self.ty;
        let el = &self.el;
        let raw = &self.raw;
        let known = known();
        return FlagSite {
            visibility: Some(quote! { pub }),
            konst: self.konst.value.clone(),
            track_caller: self.track_retain(),
            track_rejecting: self.track_rejecting(),
            raw: quote! { #el },
            flag: quote! { #ty },
            bits: quote! { #raw(self) },
            from_bits: self.vl_from_bits_body(),
            try_from_bits: self.vl_try_from_bits_body(),
            known: quote! { #known },
            zero: quote! { 0 },
            ops: BitOps { int: None },
        };
    }

    /// One constant for each flag, such as `PermValue::Read`.
    fn vl_named_values(&self) -> TokenStream {
        let ty = &self.ty;
        let el = &self.el;
        let or_panic = self.vl_or_panic();
        let mut values = TokenStream::new();
        for it in &self.items {
            values.extend(quote! {
                #[allow(non_upper_case_globals)]
                pub const #it: Self = #or_panic(#ty::#it as #el);
            });
        }
        return values;
    }

    /// The name of an item that `numeric` generates for the value type.
    fn vl_name(
        &self,
        name: NumericName,
    ) -> Ident {
        return integral_name(&self.vl, name);
    }

    /// The helper type of the value type, which holds generated functions.
    fn vl_items(&self) -> TokenStream {
        let name = self.vl_name(NumericName::Items);
        return path_of(&name, &syn::Generics::default());
    }

    /// The function that makes a value, or panics if it is not valid.
    fn vl_or_panic(&self) -> TokenStream {
        let items = self.vl_items();
        let or_panic = self.vl_name(NumericName::OrPanic);
        return quote! { #items::#or_panic };
    }

    /// Makes the compiler look at each constant, even if nobody uses it. So a
    /// flag that is not valid is always an error.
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

    /// `KNOWN`: the bits of all flags together.
    fn known_const(&self) -> TokenStream {
        let el = &self.el;
        let known = known();
        let all_bits = self.all_bits();
        return quote! {
            const #known: #el = #all_bits;
        };
    }

    /// Makes a value of bits that were already checked.
    fn vl_of_bits(&self) -> TokenStream {
        let unstorable = self.messages.panic(self.storage.unstorable());
        let storage = self
            .storage
            .storage_expression(quote! { bits }, &unstorable);
        return quote! { Self(#storage) };
    }

    /// The body of `from_bits_retain`. It panics if the bits are not valid.
    fn vl_from_bits_body(&self) -> TokenStream {
        if !self.cfg.int.validation.has_validation() {
            let or_panic = self.vl_or_panic();
            return quote! { #or_panic(bits) };
        }

        return zz::unwrap_or_panic(
            quote! { Self::try_make(bits) },
            &self.messages.panic(Failure::Value),
        );
    }

    /// The body of `from_bits` once the bits are known: `None` if they are not
    /// valid.
    fn vl_try_from_bits_body(&self) -> TokenStream {
        if !self.cfg.int.validation.has_validation() {
            return quote! {
                ::core::option::Option::Some(Self::from_bits_retain(bits))
            };
        }

        return quote! {
            match Self::try_make(bits) {
                ::core::result::Result::Ok(value) => {
                    ::core::option::Option::Some(value)
                }
                ::core::result::Result::Err(_) => ::core::option::Option::None,
            }
        };
    }

    /// `#[track_caller]` for functions that could panic. They only can if there
    /// is a `domain`.
    fn track_retain(&self) -> Option<TokenStream> {
        let validated = self.cfg.int.validation.has_validation();
        return FnAttrs::of(validated, Output::Unmarked).track_caller;
    }

    /// `#[track_caller]` for `from_bits`. Invalid bits give `None`, so it can
    /// only panic when it stores valid ones.
    fn track_rejecting(&self) -> Option<TokenStream> {
        let validated = self.cfg.int.validation.has_validation();
        let panics = self.storage.rejecting_write_panics(validated);
        return FnAttrs::of(panics, Output::Unmarked).track_caller;
    }

    /// `Display` for the value type: `Read | Write | 0x80`. The last part is
    /// what belongs to no flag.
    fn vl_display_impl(&self) -> Option<TokenStream> {
        if !self.own.display {
            return None;
        }

        let ty = &self.ty;
        let vl = &self.vl;
        let flags = facet_item("flags");
        return Some(quote! {
            impl ::core::fmt::Display for #vl {
                #[inline(always)]
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return #flags::format::<#ty>(self.bits(), formatter);
                }
            }
        });
    }

    /// `FromStr` for both types: a single name for the enum, and text such as
    /// `Read | Write` for the value type. Also the error type, if it has its
    /// own.
    fn ekran_from_str(
        &self,
        validation: &zz::Validation,
    ) -> (Option<TokenStream>, Option<(TokenStream, Ident)>) {
        if !self.own.from_str {
            return (None, None);
        }

        let ty = &self.ty;
        let vl = &self.vl;
        let error = match &self.parse_error {
            Some(name) => quote! { #name },
            None => quote! { () },
        };
        let flags = facet_item("flags");
        let parsed = validation.construct(
            zz::Check::Validate,
            zz::OnInvalid::Err(error.clone()),
            self.vl_of_bits(),
        );
        let impls = quote! {
            impl ::core::str::FromStr for #ty {
                type Err = ();

                #[inline(always)]
                fn from_str(
                    source: &::core::primitive::str,
                ) -> ::core::result::Result<Self, Self::Err> {
                    return Self::from_name(source).ok_or(());
                }
            }

            impl ::core::str::FromStr for #vl {
                type Err = #error;

                #[inline(always)]
                fn from_str(
                    source: &::core::primitive::str,
                ) -> ::core::result::Result<Self, Self::Err> {
                    let bits = match #flags::parse::<#ty>(source) {
                        ::core::result::Result::Ok(bits) => bits,
                        ::core::result::Result::Err(_) => {
                            return ::core::result::Result::Err(#error);
                        }
                    };

                    #parsed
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

    /// `Serialize` and `Deserialize` for both types. The facet crate does the
    /// work.
    fn ekran_serde(&self) -> TokenStream {
        let Some(repr) = self.cfg.serde
        else {
            return TokenStream::new();
        };
        let serde = facet_item("serde");
        let variant = repr.variant();
        let repr = quote! { #serde::FlagRepr::#variant };
        return [
            (
                &self.ty,
                ("serialize_flag", true),
                ("deserialize_flag", true),
            ),
            (
                &self.vl,
                ("serialize_flags", self.own.serialize),
                ("deserialize_flags", self.own.deserialize),
            ),
        ]
        .into_iter()
        .map(|(ty, (serialize, writes), (deserialize, reads))| {
            let serialize = format_ident!("{serialize}");
            let deserialize = format_ident!("{deserialize}");
            let serialized = writes.then(|| {
                quote! { return #serde::#serialize(self, serializer, #repr); }
            });
            let deserialized = reads.then(|| {
                quote! { return #serde::#deserialize(deserializer, #repr); }
            });
            return zz::serde_impls(
                ty,
                serialized.as_ref(),
                deserialized.as_ref(),
            );
        })
        .collect();
    }

    /// `From` and `!` for the value type.
    fn ekran_vl_impls(&self) -> TokenStream {
        let ty = &self.ty;
        let vl = &self.vl;
        let konst = &self.konst.not;
        let track_caller = self.track_retain();
        let not = self.own.not.then(|| {
            return quote! {
                #konst impl ::core::ops::Not for #vl {
                    type Output = Self;

                    #[inline(always)]
                    #track_caller
                    fn not(self) -> Self::Output {
                        return self.complemented();
                    }
                }
            };
        });

        return quote! {
            impl ::core::convert::From<#ty> for #vl {
                #[inline(always)]
                #track_caller
                fn from(flag: #ty) -> Self {
                    return flag.into_value();
                }
            }

            #not
        };
    }

    // ---------------------------------

    /// How the enum's functions that return a set look for this type.
    fn enum_site(&self) -> EnumSite {
        let (vl, el) = (&self.vl, &self.el);
        let known = known();
        return EnumSite {
            visibility: Some(quote! { pub }),
            konst: self.konst.value.clone(),
            track_caller: self.track_retain(),
            track_rejecting: self.track_rejecting(),
            docs: false,
            value: quote! { #vl },
            output: quote! { #vl },
            raw: quote! { #el },
            all: quote! { return #vl::from_bits_retain(#known); },
            all_unknown: quote! { #vl::from_bits_retain(!#known) },
        };
    }

    /// `name`, `items` and `raw`. They are methods of the enum (`inherent`), or
    /// belong to the trait `FlagEnum`, which also has `from_name`. If both
    /// exist, the trait calls the methods.
    fn ty_required(
        &self,
        inherent: bool,
    ) -> TokenStream {
        let ty = &self.ty;
        let el = &self.el;
        let visibility = inherent.then(|| quote! { pub });
        let must_use = inherent.then(|| quote! { #[must_use] });
        let konst = self.konst.value.as_ref().filter(|_| inherent);
        let from_name = (!inherent).then(|| {
            let arms = self.items.iter().map(|it| {
                let name = it.unraw().to_string();
                return quote! {
                    #name => ::core::option::Option::Some(#ty::#it),
                };
            });
            return quote! {
                #[inline(always)]
                fn from_name(
                    name: &::core::primitive::str,
                ) -> ::core::option::Option<Self> {
                    return match name {
                        #(#arms)*
                        _ => ::core::option::Option::None,
                    };
                }
            };
        });
        if !inherent && self.inline_values() {
            return quote! {
                #[inline(always)]
                fn name(self) -> &'static ::core::primitive::str {
                    return Self::name(self);
                }

                #[inline(always)]
                fn items() -> &'static [Self] {
                    return Self::items();
                }

                #from_name

                #[inline(always)]
                fn raw(self) -> #el {
                    return Self::raw(self);
                }
            };
        }
        let name_arms = self
            .items
            .iter()
            .map(|it| {
                let name = it.unraw().to_string();
                return quote! { #ty::#it => #name, };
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

            #from_name

            #must_use
            #[inline(always)]
            #visibility #konst fn raw(self) -> #el {
                return self as #el;
            }
        };
    }

    /// The bits of all flags, combined with `|`.
    fn all_bits(&self) -> TokenStream {
        let ty = &self.ty;
        let el = &self.el;
        let all_bits = self.items.iter();
        return quote! { 0 as #el #(| (#ty::#all_bits as #el))* };
    }

    /// The methods of the enum.
    fn ekran_ty_impl(&self) -> TokenStream {
        if !self.inline_values() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let vl = &self.vl;
        let konst = &self.konst.value;
        let track_caller = self.track_retain();
        let required = self.ty_required(true);
        let site = self.enum_site();
        let (all, inserted) = (site.all(), site.inserted());
        let delegates = site.delegates();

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

                #inserted

                #delegates
            }
        };
    }

    /// The operators and comparisons of the enum.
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

    /// `Display` for the enum: the name of the flag.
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

    /// The operators of the enum. The result is always a set.
    fn ty_operator_impls(&self) -> TokenStream {
        let flags = &self.cfg.int.flags;
        let mut impls = TokenStream::new();
        for op in OPS.iter().filter(|op| flags.has(NumericFlag::of_op(op.op))) {
            match op.kind {
                OpKind::Bitwise => self.ty_bit_operator_impl(op, &mut impls),
                OpKind::Shift => self.ty_shift_impl(op, &mut impls),
                OpKind::Arith | OpKind::Unary => {}
            }
        }
        return impls;
    }

    /// `flag << 1` and `flag >> 1`.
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
        // A shift by too many bits panics too.
        let arithmetic = self.cfg.int.overlay.arithmetic();
        let panics = self.cfg.int.validation.has_validation()
            || numeric::compute::arithmetic_panics(arithmetic, op);
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(panics, Output::Unmarked);
        out.extend(quote! {
            #konst impl ::core::ops::#operator<::core::primitive::u32> for #ty {
                type Output = #value;

                #[inline(always)]
                #track_caller
                fn #method(self, rhs: ::core::primitive::u32) -> Self::Output {
                    return self.into_value() #symbol rhs;
                }
            }
        });
    }

    /// `flag & x`, `flag | x` and `flag ^ x`. `x` can be a flag, a set or a
    /// friend. Only the result has to be valid.
    fn ty_bit_operator_impl(
        &self,
        op: &OpSpec,
        out: &mut TokenStream,
    ) {
        let ty = &self.ty;
        let value = &self.vl;
        let parameter = generated("__T");
        let facet = self.root_facet();
        let seal = facet.path("Seal", value);
        let bit_capability = facet.path("Bit", value);
        let is_konst = self.cfg.int.konst_for(&op.konsts());
        let konst = Konst::konst(is_konst);
        let bounds = Konst::bound(is_konst, seal.clone());
        let operator = format_ident!("{}", op.trait_name);
        let method = format_ident!("{}", op.method);
        let symbol = op.token();
        let track_caller = self.track_retain();
        out.extend(quote! {
            #konst impl<#parameter> ::core::ops::#operator<#parameter> for #ty
            where
                #parameter: #bit_capability + #bounds,
            {
                type Output = #value;

                #[inline(always)]
                #track_caller
                fn #method(self, rhs: #parameter) -> Self::Output {
                    let rhs = <#parameter as #seal>::conversion(rhs);
                    return #value::from_bits_retain(self.raw() #symbol rhs);
                }
            }
        });
    }

    /// Compares a flag with a set.
    fn ty_comparison_impls(&self) -> TokenStream {
        let ty = &self.ty;
        let value = &self.vl;
        let int = &self.cfg.int;

        let eq = int.flags.has(NumericFlag::PartialEq).then(|| {
            let konst = Konst::konst(int.konst_for(&[
                Konsts::PartialEq,
                Konsts::Comparison,
            ]));
            return quote! {
                #konst impl ::core::cmp::PartialEq<#value> for #ty {
                    #[inline(always)]
                    fn eq(&self, rhs: &#value) -> ::core::primitive::bool {
                        return self.raw() == rhs.raw();
                    }
                }

                #konst impl ::core::cmp::PartialEq<#ty> for #value {
                    #[inline(always)]
                    fn eq(&self, rhs: &#ty) -> ::core::primitive::bool {
                        return self.raw() == rhs.raw();
                    }
                }
            };
        });

        let ord = int.flags.has(NumericFlag::PartialOrd).then(|| {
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

    /// `!flag`: a set of all other flags.
    fn ty_not_impl(&self) -> TokenStream {
        if !self.own.not {
            return TokenStream::new();
        }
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

    /// The traits of the facet crate for both types.
    fn make_facet_flags(&self) -> TokenStream {
        let ty = &self.ty;
        let vl = &self.vl;
        let el = &self.el;
        let konst = Konst::konst(self.cfg.int.konst_for(&[Konsts::Facet]));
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
        .map(facet_item);
        let required = self.ty_required(false);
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

    /// Imports these traits, if the generated code calls their methods.
    fn facet_imports(&self) -> TokenStream {
        let inline = self.inline_values();
        let flag_enum = (!inline || self.own.from_str).then(|| {
            let path = facet_item("FlagEnum");
            return quote! { use #path as _; };
        });
        let flag_set = (!inline).then(|| {
            let path = facet_item("FlagSet");
            return quote! { use #path as _; };
        });
        return quote! {
            #flag_enum
            #flag_set
        };
    }

    /// The friends of the enum.
    fn ekran_friendship(&self) -> TokenStream {
        let relation_ident = &self.el;
        let relation: syn::Type = parse_quote! { #relation_ident };
        let friends = self
            .cfg
            .friends
            .iter()
            .map(|friend| self.protocol_friend(friend))
            .vec();
        // The traits of the facet crate need the value type here.
        let target = &self.vl;
        let proofs = self.friend_proofs();
        let protocol = emit_protocol(Protocol {
            target: quote! { #target },
            generics: syn::Generics::default(),
            relation,
            friends,
            target_conversion: None,
            construction: None,
            konst: self.cfg.int.konst_for(&[Konsts::Friendship]),
            facet: self.root_facet(),
        })
        .tokens;
        return quote! { #proofs #protocol };
    }

    /// The proofs that every value of a friend fits into the primitive.
    fn friend_proofs(&self) -> TokenStream {
        let target = self.ty.unraw().to_string();
        return self
            .cfg
            .friends
            .iter()
            .filter(|it| it.conv.is_none() && it.source_primitive().is_none())
            .map(|friend| {
                let domain = int_domain(friend.source_path());
                let source = friend.spelled();
                let el = Num::Int(self.el);
                let exact = exact_int(&domain, el, &source, &target);
                return quote! { const _: () = { #exact }; };
            })
            .collect();
    }

    /// The facet crate's traits for the friends of the enum. They have their
    /// own token, so that they are not mixed up with the friends of the value
    /// type (ADR 0038).
    fn root_facet(&self) -> FacetProtocol {
        return FacetProtocol {
            token: self.names.get(BitflagName::Token),
        };
    }

    /// One friend: what it can do, and how it becomes bits.
    fn protocol_friend(
        &self,
        friend: &Friend,
    ) -> ProtocolFriend {
        let capabilities = friend
            .capabilities
            .iter()
            .map(|written| {
                return Capability::of(written)
                    .expect("bitflag root capabilities are validated");
            })
            .vec();
        let relation = &self.el;
        let conversion = match &friend.conv {
            Some(conv) => {
                let conv = anchor_path(conv);
                quote! {
                    return #conv(self);
                }
            }
            None if friend.source_primitive().is_some() => quote! {
                let relation: #relation = self.into();
                return relation;
            },
            None => {
                let source = friend.source_path();
                let raw = friend.reader(format_ident!("raw"));
                let domain = int_domain(&source);
                let fits = published_fits(Num::Int(self.el), &domain);
                let target = self.ty.unraw().to_string();
                let panic = outside_published(friend, &target);
                quote! {
                    let wide = <#source>::#raw(self);
                    if const { !#domain.is_vouched() } {
                        let fits = #fits;
                        if !fits {
                            #panic
                        }
                    }
                    return wide as #relation;
                }
            }
        };

        let ty = friend.ty_tokens();
        return ProtocolFriend {
            ty: syn::parse_quote! { #ty },
            capabilities,
            conversion: Some(conversion),
            conversion_panics: friend.conv.is_none()
                && friend.source_primitive().is_none(),
            seal_cfg: TokenStream::new(),
            capability_cfgs: Default::default(),
            doc: None,
            make_with: None,
            try_make_with: TryMakeWith::Target,
            make_panics: false,
            try_make_panics: false,
            rescale: None,
            narrow: None,
            implied: None,
        };
    }
}

/// The name of an item that `numeric` generates for the type `vl`.
fn integral_name(
    vl: &Ident,
    name: NumericName,
) -> Ident {
    return Names::<NumericName>::default()
        .resolve(vl.clone())
        .get(name);
}

/// The name of the constant with the bits of all flags.
fn known() -> Ident {
    return format_ident!("KNOWN");
}

/// The constant that `numeric` generates with `core_bits`.
const CORE_BITS_BITS: &str = "BITS";
