//! `packed`: a named-field struct becomes a transparent unsigned integer
//! whose fields are typed bit windows, `#[bits(LO..HI)]` or `#[bit(N)]`,
//! bit 0 least significant.
//!
//! A window holds the low bits of its field's raw value; a read restores
//! the raw value as `as` widens it. Every field value is valid for its type,
//! and rustc proves at compile time that each wrapper field's values fit its
//! window, so `make` and the `with_*` setters never validate; only raw
//! ingress (`try_make`, Serde) does. Unclaimed bits are always zero, which
//! keeps the representation canonical: raw equality is field equality.
//!
//! The integral core (`try_make`, `raw`, comparisons, `Hash`, Serde, and the
//! `Within` source items) comes from `integral::maker::ekran_with`, validated by one
//! generated callback.

use proc_macro2::{
    Ident,
    Literal,
    Span,
    TokenStream,
};
use quote::ToTokens;
use syn::ext::IdentExt as _;
use syn::parse::{
    Parse,
    ParseStream,
    Parser as _,
};
use syn::spanned::Spanned as _;
use syn::{
    Attribute,
    Fields,
    Item,
    ItemStruct,
    LitInt,
    Meta,
    Path,
    Token,
    Type,
    TypePath,
    Visibility,
    parse_quote,
};

use crate::domain::within::{
    Form,
    Opaque,
    Piece,
    emit_messages,
};
use crate::integral::cfg::{
    NonZeroPolicy,
    WrapperWide,
};
use crate::integral::flags::{
    IntegralFlag,
    IntegralFlags,
    IntegralName,
};
use crate::integral::storage::StoragePlan;
use crate::zmachinery::rt::engines::{
    Part,
    WITHIN,
};
use crate::zmachinery::zz_carrier::{
    path_of,
    vouched,
};
use crate::zmachinery::zz_flags::{
    Flag,
    FlagRow,
    FlagSettings,
    Flags,
};
use crate::zmachinery::zz_hide::{
    Envelope,
    HideCfg,
    HideIn,
    Hideable,
    Written,
    anchor_type,
};
use crate::zmachinery::zz_lib::{
    Failure,
    FnAttrs,
    ItemAttr,
    Key,
    Konst,
    Konsts,
    NUMERIC_LINTS,
    Named as _,
    Output,
    Site,
    StdTrait,
    check_attributes,
    derive_attr,
    lint_scope,
    one_or_list,
    parse_inner,
    reject_generics,
};
use crate::zmachinery::zz_names::{
    ItemName,
    NameKey,
    Names,
    ResolvedNames,
};
use crate::zmachinery::zz_quote::{
    quote,
    quote_spanned,
};
use crate::zmachinery::zz_runner::{
    MkErr,
    spelled,
};
use crate::zmachinery::zz_values::{
    F,
    Int,
    N,
    Num,
    Width,
};
use crate::{
    integral,
    marker_tree,
};

/// The item shape `packed` accepts.
const SHAPE: &str = "`packed` needs a non-generic struct with named fields";

/// A field's position attributes, the only ones besides doc comments: the
/// fields become bits, so nothing else would reach the output.
const BITS: &str = "bits";
const BIT: &str = "bit";
const POSITIONS: [&str; 2] = [
    BITS,
    BIT,
];
const POSITION: &str = "each field needs one `#[bits(..)]` or `#[bit(..)]`";

/// What a packed record may write itself, with the flag of typekin's own;
/// its `#[repr]`, `Clone`, and `Copy` are always typekin's.
const ITEM_ATTRS: [(ItemAttr, PackedFlag); 6] = [
    (ItemAttr::Derive(StdTrait::Debug), PackedFlag::Debug),
    (ItemAttr::Derive(StdTrait::Eq), PackedFlag::Eq),
    (ItemAttr::Derive(StdTrait::Hash), PackedFlag::Hash),
    (ItemAttr::Derive(StdTrait::Ord), PackedFlag::Ord),
    (ItemAttr::Derive(StdTrait::PartialEq), PackedFlag::Eq),
    (ItemAttr::Derive(StdTrait::PartialOrd), PackedFlag::Ord),
];

/// The field type that takes one bit.
const BOOL: &str = "bool";

/// The modules a primitive's path may name it through: `core::primitive::u8`.
const PRIMITIVE_ROOTS: [&str; 2] = [
    "core",
    "std",
];
const PRIMITIVE_MODULE: &str = "primitive";

/// Field types rejected by name: floats and text.
const FLOATS: [&str; 2] = [
    "f16",
    "f128",
];
const TEXT: &str = "String";

/// The integral inherent functions every packed record has, which a field
/// name cannot take.
const INTEGRAL_FNS: [&str; 2] = [
    "raw",
    "try_make",
];

/// The integral core every packed record keeps: storage and layout, raw
/// ingress and access. The `Within` source items and the friend protocol
/// parts it uses come without a flag.
const CORE: &[IntegralFlag] = &[
    IntegralFlag::Clone,
    IntegralFlag::Copy,
];

/// The integral flags each packed flag turns on.
const FORWARDED: &[(PackedFlag, &[IntegralFlag])] = &[
    (
        PackedFlag::Eq,
        &[
            IntegralFlag::PartialEq,
            IntegralFlag::Eq,
        ],
    ),
    (PackedFlag::Hash, &[IntegralFlag::Hash]),
    (
        PackedFlag::Ord,
        &[
            IntegralFlag::PartialOrd,
            IntegralFlag::Ord,
        ],
    ),
    (PackedFlag::Serde, &[IntegralFlag::Serde]),
];

/// The whole expansion: the record first, then the values struct and the
/// generated code.
pub(crate) fn ekran(
    cfg: Box<Cfg>,
    item: PackedItem,
) -> syn::Result<TokenStream> {
    let PackedItem(mut item) = item;
    let repr = cfg.repr()?;
    reject_generics(&item.generics, SHAPE)?;
    check_attributes(&item, &POSITIONS, &ITEM_ATTRS, cfg.flags)?;

    let mut envelope =
        Envelope::new(&*cfg, &mut item, None::<&marker_tree::Cfg>)?;
    envelope.prepare(&mut item);
    let fields = parse_fields(&item, repr, envelope.is_hidden())?;
    let maker = Maker::new(cfg, item.ident.clone(), repr, fields)?;

    let declared = envelope.declared().clone();
    if maker.cfg.flags.has(PackedFlag::ValuesStruct) {
        envelope
            .export(declared.clone(), maker.names.item(PackedName::Values))?;
    }
    let attributes = maker.attributes();
    let storage = maker.storage.field_type();
    item.fields = Fields::Unnamed(parse_quote! { (#storage) });
    item.semi_token = Some(Default::default());
    let _emission = envelope.emission();
    let (implementation, error_names) = maker.ekran(&envelope)?;
    for name in error_names {
        envelope.export(declared.clone(), name)?;
    }

    return Ok(envelope.finish(attributes, item, implementation));
}

// =============================================================================

/// The annotated struct; any other item fails at its span.
pub(crate) struct PackedItem(ItemStruct);

impl Parse for PackedItem {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        return match input.parse::<Item>()? {
            Item::Struct(item) => Ok(Self(item)),
            other => other.fail(SHAPE),
        };
    }
}

impl ToTokens for PackedItem {
    fn to_tokens(
        &self,
        tokens: &mut TokenStream,
    ) {
        self.0.to_tokens(tokens);
    }
}

impl Hideable for PackedItem {
    fn ident(&self) -> &Ident {
        return Hideable::ident(&self.0);
    }

    fn visibility_mut(&mut self) -> &mut Visibility {
        return self.0.visibility_mut();
    }

    fn generics_mut(&mut self) -> &mut syn::Generics {
        return self.0.generics_mut();
    }

    fn attrs(&self) -> &[Attribute] {
        return self.0.attrs();
    }

    fn nested_attributes(&self) -> impl Iterator<Item = &Attribute> {
        return self.0.nested_attributes();
    }

    fn rewrite_nested_visibility(&mut self) {
        self.0.rewrite_nested_visibility();
    }
}

// =============================================================================

/// Bits `lo..hi` of the raw value, bit 0 least significant.
#[derive(Clone, Copy, Debug)]
struct Window {
    lo: u32,
    hi: u32,
    /// Written `#[bit(N)]`.
    single: bool,
}

impl Window {
    fn width(self) -> u32 {
        return self.hi - self.lo;
    }

    /// The window's bits in place.
    fn mask(self) -> u128 {
        return ones(self.width()) << self.lo;
    }

    fn overlaps(
        self,
        that: Self,
    ) -> bool {
        return self.lo < that.hi && that.lo < self.hi;
    }

    /// `bit 9` or `bits 10..16`, for diagnostics.
    fn text(self) -> String {
        return window_text(self.single, self.lo.into(), self.hi.into());
    }

    /// `verb` after [`Self::text`]: `exceeds` after one bit, else `exceed`.
    fn agree(
        self,
        verb: &str,
    ) -> String {
        return agree(self.single, verb);
    }
}

/// `bit 9` or `bits 10..16`: bits `lo..hi`, written `#[bit(..)]` when
/// `single`.
fn window_text(
    single: bool,
    lo: u128,
    hi: u128,
) -> String {
    return match single {
        true => format!("bit {lo}"),
        false => format!("bits {lo}..{hi}"),
    };
}

/// `verb` after [`window_text`]: `exceeds` after one bit, else `exceed`.
fn agree(
    single: bool,
    verb: &str,
) -> String {
    return match single {
        true => format!("{verb}s"),
        false => verb.to_string(),
    };
}

/// The low `bits` bits set.
fn ones(bits: u32) -> u128 {
    return match bits {
        128 => u128::MAX,
        _ => (1u128 << bits) - 1,
    };
}

/// The bits some field's window claims.
fn claimed(fields: &[Field]) -> u128 {
    return fields.iter().fold(0, |it, field| it | field.window.mask());
}

/// `n bit` or `n bits`.
fn bit_count(bits: u32) -> String {
    return match bits {
        1 => "1 bit".to_string(),
        _ => format!("{bits} bits"),
    };
}

/// A field type's encoding.
#[derive(Clone, Copy, Debug)]
enum Shape {
    /// One bit.
    Bool,
    /// Exactly its own width, cast.
    Primitive(N),
    /// A typekin integer type: built from its raw value with `try_make`, its
    /// fit proven at compile time.
    Wrapper,
}

/// One field: its accessors' name, visibility, and docs, and its window.
struct Field {
    name: Ident,
    vis: Visibility,
    docs: Vec<Attribute>,
    /// The field's type as the code names it ([`anchor_type`]).
    ty: Type,
    /// The field's type as written, for messages.
    written: Type,
    shape: Shape,
    window: Window,
}

/// Every field with its window, checked against `repr` and each other.
/// Hidden, a private field's accessors become visible to the defining
/// module (`pub(super)`), as the field itself was.
fn parse_fields(
    item: &ItemStruct,
    repr: N,
    hidden: bool,
) -> syn::Result<Vec<Field>> {
    let Fields::Named(named) = &item.fields
    else {
        return item.ident.fail(SHAPE);
    };
    if named.named.is_empty() {
        return item.ident.fail("`packed` needs at least one field");
    }
    let mut fields = Vec::<Field>::new();
    for field in &named.named {
        let name = field.ident.clone().expect("named fields have names");
        let (window, span) = window_of(field, repr)?;
        let shape = shape_of(&field.ty, window, span)?;
        if let Some(other) = fields.iter().find(|it| it.window.overlaps(window))
        {
            return span.fail(format!(
                "{} of `{}` {} {} of `{}`",
                window.text(),
                name.unraw(),
                window.agree("overlap"),
                other.window.text(),
                other.name.unraw(),
            ));
        }
        fields.push(Field {
            vis: accessor_visibility(&field.vis, hidden),
            docs: field
                .attrs
                .iter()
                .filter(|it| it.path().is_ident("doc"))
                .cloned()
                .collect(),
            ty: anchor_type(&field.ty),
            written: field.ty.clone(),
            name,
            shape,
            window,
        });
    }
    return Ok(fields);
}

/// The accessors' visibility: the field's, one module deeper when hidden.
/// `pub(super)` was already re-anchored (`Envelope::prepare`).
fn accessor_visibility(
    visibility: &Visibility,
    hidden: bool,
) -> Visibility {
    let private = match visibility {
        Visibility::Inherited => true,
        Visibility::Restricted(it) => it.path.is_ident("self"),
        Visibility::Public(_) => false,
    };
    return match hidden && private {
        true => parse_quote! { pub(super) },
        false => visibility.clone(),
    };
}

/// The field's one position attribute; `check_attributes` let only doc
/// comments beside it.
fn window_of(
    field: &syn::Field,
    repr: N,
) -> syn::Result<(Window, Span)> {
    let mut found = None;
    for attribute in &field.attrs {
        let path = attribute.path();
        let single = path.is_ident(BIT);
        if !single && !path.is_ident(BITS) {
            continue;
        }
        if found.is_some() {
            return attribute.fail(POSITION);
        }
        let window = window_in(attribute, single, repr)?;
        found = Some((window, attribute.span()));
    }
    return match found {
        Some(it) => Ok(it),
        None => field.ident.fail(POSITION),
    };
}

/// `#[bits(LO..HI)]`, `#[bits(LO..=HI)]`, or `#[bit(N)]`, within `repr`.
fn window_in(
    attribute: &Attribute,
    single: bool,
    repr: N,
) -> syn::Result<Window> {
    let only = match single {
        true => "`#[bit(..)]` takes only a bit index",
        false => "`#[bits(..)]` takes only a bit range",
    };
    let Meta::List(list) = &attribute.meta
    else {
        return attribute.fail(only);
    };
    let parsed = match single {
        true => parse_bit.parse2(list.tokens.clone()),
        false => parse_range.parse2(list.tokens.clone()),
    };
    let (lo, end, written) = parsed.map_err(|_| list.errorful(only))?;
    if lo >= end {
        return list.fail(format!("bits {written} are empty"));
    }
    let bits = repr_bits(repr);
    if end > u128::from(bits) {
        return list.fail(format!(
            "{} {} `{}` ({bits} bits)",
            window_text(single, lo, end),
            agree(single, "exceed"),
            repr.name(),
        ));
    }
    // Both ends are at most 128, the widest `repr`.
    let [
        lo,
        hi,
    ] = [
        lo,
        end,
    ]
    .map(|it| it as u32);
    return Ok(Window { lo, hi, single });
}

/// `N`: the bit and its end, which may lie past every `repr`.
fn parse_bit(input: ParseStream) -> syn::Result<(u128, u128, String)> {
    let bit = input.parse::<LitInt>()?.base10_parse::<u64>()?;
    let bit = u128::from(bit);
    return Ok((bit, bit + 1, bit.to_string()));
}

/// `LO..HI` or `LO..=HI`: the start, the exclusive end, and the range as
/// written.
fn parse_range(input: ParseStream) -> syn::Result<(u128, u128, String)> {
    let lo = u128::from(input.parse::<LitInt>()?.base10_parse::<u64>()?);
    let inclusive = input.peek(Token![..=]);
    match inclusive {
        true => input.parse::<Token![..=]>().map(|_| ())?,
        false => input.parse::<Token![..]>().map(|_| ())?,
    }
    let hi = u128::from(input.parse::<LitInt>()?.base10_parse::<u64>()?);
    return Ok(match inclusive {
        true => (lo, hi + 1, format!("{lo}..={hi}")),
        false => (lo, hi, format!("{lo}..{hi}")),
    });
}

/// The bit width of a fixed-width integer type.
fn repr_bits(repr: N) -> u32 {
    return repr.bits_for_pointer_width(Width::W64) as u32;
}

/// The primitive a field type names: a lone identifier, or one under
/// `core::primitive` or `std::primitive`.
fn primitive_name(path: &TypePath) -> Option<&Ident> {
    if path.qself.is_some() {
        return None;
    }
    if let Some(name) = path.path.get_ident() {
        return Some(name);
    }
    let segments = &path.path.segments;
    if segments.len() != 3 || segments.iter().any(|it| !it.arguments.is_none())
    {
        return None;
    }
    let root = &segments[0].ident;
    if !PRIMITIVE_ROOTS.iter().any(|it| root == it)
        || segments[1].ident != PRIMITIVE_MODULE
    {
        return None;
    }
    return Some(&segments[2].ident);
}

/// The field type's encoding; `bool` and primitives must fill their window.
fn shape_of(
    ty: &Type,
    window: Window,
    span: Span,
) -> syn::Result<Shape> {
    let Type::Path(path) = crate::zmachinery::zz_lib::peeled(ty)
    else {
        return ty.fail(
            "packed fields are `bool`, fixed-width primitive integers, or \
            typekin integer types",
        );
    };
    let Some(name) = primitive_name(path)
    else {
        return Ok(Shape::Wrapper);
    };
    let text = name.to_string();
    if text == BOOL {
        if window.width() != 1 {
            return span.fail("`bool` takes exactly one bit; use `#[bit(N)]`");
        }
        return Ok(Shape::Bool);
    }
    if let Some(primitive) = N::of(&text) {
        if matches!(primitive, N::USIZ | N::ISIZ) {
            return ty.fail(format!(
                "`{text}` has a target-dependent width; use a fixed-width \
                integer"
            ));
        }
        let bits = repr_bits(primitive);
        if window.width() != bits {
            return span.fail(format!(
                "`{text}` needs exactly {bits} bits; use a wrapper with a \
                narrower `domain`"
            ));
        }
        return Ok(Shape::Primitive(primitive));
    }
    if F::of(&text).is_some() || FLOATS.contains(&text.as_str()) {
        return ty.fail("packed fields cannot be floats");
    }
    if text == TEXT {
        return ty.fail("packed fields cannot be text");
    }
    return Ok(Shape::Wrapper);
}

// =============================================================================

/// The record's generated code.
struct Maker {
    cfg: Box<Cfg>,
    ty: Ident,
    repr: N,
    /// The repr, as generated code names it: `::core::primitive::u32`.
    el: N,
    fields: Vec<Field>,
    names: ResolvedNames<PackedName>,
    /// The integral names the field types publish.
    integral: ResolvedNames<IntegralName>,
    storage: StoragePlan,
    int: Box<integral::cfg::Cfg>,
    /// `const` on the accessors (`konst_value`).
    konst: Option<TokenStream>,
    /// `const` on the validator whenever a const item calls it.
    valid_konst: Option<TokenStream>,
    /// The record's carrier as an expression path, which holds the
    /// validator.
    items: TokenStream,
}

impl Maker {
    fn new(
        cfg: Box<Cfg>,
        ty: Ident,
        repr: N,
        fields: Vec<Field>,
    ) -> syn::Result<Self> {
        let owner = PackedOwner {
            ty: ty.clone(),
            fields: fields.iter().map(|it| it.name.clone()).collect(),
        };
        let mut names = Names::default();
        if let Some(name) = &cfg.value_name {
            names.choose(PackedName::Values, name.clone());
        }
        let names = names.resolve(owner);
        let integral = Names::<IntegralName>::default().resolve(ty.clone());
        let items = path_of(
            &integral.get(IntegralName::Items),
            &syn::Generics::default(),
        );
        let non_zero = cfg.flags.has(PackedFlag::NonZero);
        if non_zero
            && fields.iter().all(|it| !matches!(it.shape, Shape::Wrapper))
        {
            return cfg.explicit_span(PackedFlag::NonZero).fail(
                "`non_zero` needs a field whose type can exclude zero; `bool` \
                and primitive fields admit zero",
            );
        }
        let valid = names.get(PackedName::ValidFn);
        let int = integral_cfg(
            &cfg,
            repr,
            &parse_quote! { #items::#valid },
            claimed(&fields),
        )?;
        let konst = Konst::konst(int.konst_for(&[Konsts::Value]));
        let valid_konst = Konst::konst(
            int.konst_for(&[Konsts::TryMake])
                || int.konst_for(&[Konsts::Value])
                || int.helper_konst(),
        );
        let this = Self {
            el: repr,
            storage: StoragePlan::new(repr, non_zero),
            cfg,
            ty,
            repr,
            fields,
            names,
            integral,
            int,
            konst,
            valid_konst,
            items,
        };
        this.reject_collisions()?;
        return Ok(this);
    }

    /// A field name that a generated function already takes fails.
    fn reject_collisions(&self) -> syn::Result<()> {
        let mut taken = INTEGRAL_FNS.map(str::to_string).to_vec();
        taken.push(self.integral.get(IntegralName::RawFn).to_string());
        if self.cfg.flags.has(PackedFlag::ValuesStruct) {
            taken.push(self.names.get(PackedName::MakeFn).to_string());
            taken.push(self.names.get(PackedName::FieldsFn).to_string());
        }
        taken.extend((0..self.fields.len()).map(|index| {
            return self.names.get(PackedName::Setter(index)).to_string();
        }));
        for field in &self.fields {
            let name = field.name.unraw().to_string();
            if taken.contains(&name) {
                return field.name.fail(format!(
                    "field `{name}` collides with the generated `{name}()`"
                ));
            }
        }
        return Ok(());
    }

    /// `repr(transparent)`, `Copy`, the (possibly const) `Clone` derive, and
    /// the structural comparisons of the record's flags
    /// (`Cfg::derive_comparisons`).
    fn attributes(&self) -> TokenStream {
        let derive_clone =
            self.cfg.wide.konst.derive(quote! { ::core::clone::Clone });
        let derive_comparisons = self.int.derive_comparisons(false);
        let derive_copy = derive_attr(quote! { ::core::marker::Copy });
        return quote! {
            #[repr(transparent)]
            #derive_copy
            #derive_clone
            #derive_comparisons
        };
    }

    /// The values struct and the error types beside the record, then the
    /// lint scope; and the error types' names, which `hide_in` re-exports.
    fn ekran(
        self,
        envelope: &Envelope,
    ) -> syn::Result<(TokenStream, Vec<ItemName>)> {
        let visibility = envelope.beside();
        let values = self.ekran_values(&visibility);
        // The record's own items, written before its integral core takes
        // the configuration.
        let validator = self.ekran_validator();
        let accessors = self.ekran_accessors();
        let debug = self.ekran_debug();
        let proofs = self.ekran_proofs();
        let core =
            integral::maker::ekran_with(self.ty, self.int, self.storage)?;
        let errors = core.ekran_errors(&visibility);
        let scoped = core.ekran(&visibility)?;
        let scope = lint_scope(
            NUMERIC_LINTS,
            quote! {
                #scoped

                #validator

                #accessors

                #debug

                #proofs
            },
        );
        let carrier = core.ekran_carrier();
        let implementation = quote! {
            #values

            #carrier

            #errors

            #scope
        };
        return Ok((implementation, core.error_names()));
    }

    // -------------------------------------------------------------------------
    // Encoding

    /// A shift amount or bit count.
    fn amount(value: u32) -> Literal {
        return Literal::u32_unsuffixed(value);
    }

    /// A mask, in hexadecimal, typed by its context.
    fn mask(value: u128) -> LitInt {
        return LitInt::new(&format!("{value:#x}"), Span::call_site());
    }

    /// `field`'s bits of `raw`, shifted down.
    fn bits(
        &self,
        field: &Field,
        raw: &TokenStream,
    ) -> TokenStream {
        let lo = Self::amount(field.window.lo);
        let ones = Self::mask(ones(field.window.width()));
        return quote! { ((#raw >> #lo) & #ones) };
    }

    /// `<Type>::item` of a wrapper field, spanned at the field's type: a
    /// type that has no such item (a plain enum, an alias of a primitive)
    /// fails at the field, not at the attribute.
    fn field_item(
        field: &Field,
        mut item: Ident,
    ) -> TokenStream {
        let ty = &field.ty;
        let span = ty.span();
        item.set_span(item.span().located_at(span));
        return quote_spanned! {span=> <#ty>::#item };
    }

    /// `<Type>::__TYPEKIN.item(arguments)` of a wrapper field: what its
    /// type publishes under `key` through its handle, spanned at the
    /// field's type, so a type without the handle or the item (a float
    /// wrapper) fails at the field.
    fn published(
        &self,
        field: &Field,
        key: IntegralName,
        arguments: TokenStream,
    ) -> TokenStream {
        let ty = &field.ty;
        let span = ty.span();
        let mut handle = self.integral.get(IntegralName::Handle);
        handle.set_span(handle.span().located_at(span));
        let mut item = self.integral.get(key);
        item.set_span(item.span().located_at(span));
        let handle = quote_spanned! {span=> <#ty>::#handle };
        return quote! { #handle.#item(#arguments) };
    }

    /// A wrapper field's raw value from its bits of `raw`, as its
    /// constructors take it: sign-extended when its raw type is signed.
    fn wrapper_raw(
        &self,
        field: &Field,
        raw: &TokenStream,
    ) -> TokenStream {
        let bits = self.bits(field, raw);
        let pad = Self::amount(repr_bits(self.repr) - field.window.width());
        let signed = self.repr.signed();
        let raw_type =
            self.published(field, IntegralName::WithinRaw, TokenStream::new());
        return quote! {
            if #raw_type.0 {
                (((#bits << #pad) as #signed) >> #pad) as _
            }
            else {
                #bits as _
            }
        };
    }

    /// Whether `field`'s type vouches for its published domain
    /// (`typekin::proof::Voucher`), as a `const` boolean: the window
    /// proofs and `make`'s trust in its values hold only then. Spanned at
    /// the field's type, as `published` is.
    fn vouched(
        &self,
        field: &Field,
    ) -> TokenStream {
        let ty = &field.ty;
        let span = ty.span();
        let mut handle = self.integral.get(IntegralName::Handle);
        handle.set_span(handle.span().located_at(span));
        let mut voucher = self.integral.get(IntegralName::VoucherFn);
        voucher.set_span(voucher.span().located_at(span));
        return vouched(
            self.int.rt.as_ref(),
            quote! { #ty },
            &handle,
            &voucher,
        );
    }

    /// Whether every wrapper field's type vouches for its published domain.
    fn all_vouched(&self) -> TokenStream {
        let vouched = self
            .fields
            .iter()
            .filter(|it| matches!(it.shape, Shape::Wrapper))
            .map(|it| self.vouched(it));
        return quote! { (true #(&& #vouched)*) };
    }

    /// `value`, a valid value of `field`'s type, in place in the raw type.
    /// An unsigned wrapper's value is proven to fit its window as it is; a
    /// signed one's sign extension is masked off, and so is every value of
    /// a type that does not vouch for its domain, so it never reaches
    /// another field's bits.
    fn encode(
        &self,
        field: &Field,
        value: &TokenStream,
    ) -> TokenStream {
        let el = &self.el;
        let lo = Self::amount(field.window.lo);
        return match field.shape {
            Shape::Bool => quote! { ((#value as #el) << #lo) },
            Shape::Primitive(primitive) => {
                let unsigned = primitive.unsigned();
                quote! { ((#value as #unsigned as #el) << #lo) }
            }
            Shape::Wrapper => {
                let raw = Self::field_item(
                    field,
                    self.integral.get(IntegralName::RawFn),
                );
                let raw_type = self.published(
                    field,
                    IntegralName::WithinRaw,
                    TokenStream::new(),
                );
                let vouched = self.vouched(field);
                let ones = Self::mask(ones(field.window.width()));
                quote! {
                    ({
                        let __bits = #raw(#value) as #el;
                        if #raw_type.0 || !#vouched {
                            __bits & #ones
                        }
                        else {
                            __bits
                        }
                    } << #lo)
                }
            }
        };
    }

    /// The record built from `raw`, which every field value fits: debug
    /// builds check it. Where a field's type does not vouch for its domain
    /// (`typekin::proof`), release builds validate it too and panic as
    /// `try_make` rejects.
    fn construct(&self) -> TokenStream {
        let valid: Path = {
            let (items, valid) =
                (&self.items, self.names.get(PackedName::ValidFn));
            parse_quote! { #items::#valid }
        };
        let messages = self.int.messages(&self.ty, Num::Int(self.repr));
        let zero = messages.panic(Failure::Zero);
        let storage = self.storage.storage_expression(quote! { __raw }, &zero);
        let violated = "typekin packed record invariant violated";
        let built = crate::zmachinery::zz_lib::Validation::new(
            None,
            core::slice::from_ref(&valid),
            &quote! { __raw },
        )
        .construct(
            crate::zmachinery::zz_lib::Check::DebugOnly(violated),
            crate::zmachinery::zz_lib::OnInvalid::Panic(violated.to_string()),
            quote! { Self(#storage) },
        );
        if !self.has_wrappers() {
            return built;
        }
        let vouched = self.all_vouched();
        let panic = crate::zmachinery::zz_lib::panic_with(
            &messages.panic(Failure::Value),
        );
        return quote! {
            if !#vouched && !#valid(__raw) {
                #panic
            }
            #built
        };
    }

    /// Whether some field is a typekin type, whose published domain the
    /// record's proofs read.
    fn has_wrappers(&self) -> bool {
        return self
            .fields
            .iter()
            .any(|it| matches!(it.shape, Shape::Wrapper));
    }

    // -------------------------------------------------------------------------
    // Emitters

    /// The field values of `make` and `fields`.
    fn ekran_values(
        &self,
        visibility: &Visibility,
    ) -> TokenStream {
        if !self.cfg.flags.has(PackedFlag::ValuesStruct) {
            return TokenStream::new();
        }

        let values = self.names.get(PackedName::Values);
        let flags = &self.cfg.flags;
        let debug = flags
            .has(PackedFlag::Debug)
            .then(|| quote! { , ::core::fmt::Debug });
        let eq = flags
            .has(PackedFlag::Eq)
            .then(|| quote! { , ::core::cmp::PartialEq, ::core::cmp::Eq });
        let hash = flags
            .has(PackedFlag::Hash)
            .then(|| quote! { , ::core::hash::Hash });
        let doc = format!(" The field values of [`{}`].", self.ty.unraw());
        let fields = self.fields.iter().map(|field| {
            let Field {
                name,
                vis,
                docs,
                ty,
                ..
            } = field;
            return quote! {
                #(#docs)*
                #vis #name: #ty,
            };
        });
        let derive = derive_attr(quote! {
            ::core::clone::Clone, ::core::marker::Copy #debug #eq #hash
        });
        return quote! {
            #[doc = #doc]
            #derive
            #visibility struct #values {
                #(#fields)*
            }
        };
    }

    /// The validation callback of raw ingress: unclaimed bits are zero, and
    /// each wrapper field's bits are a valid value of its type.
    fn ekran_validator(&self) -> TokenStream {
        let el = &self.el;
        let items = &self.items;
        let valid = self.names.get(PackedName::ValidFn);
        let konst = &self.valid_konst;
        let raw = quote! { __raw };
        let unclaimed = ones(repr_bits(self.repr)) & !claimed(&self.fields);
        let gaps = (unclaimed != 0).then(|| {
            let unclaimed = Self::mask(unclaimed);
            quote! {
                if __raw & #unclaimed != 0 {
                    return false;
                }
            }
        });
        let checks = self
            .fields
            .iter()
            .filter(|it| matches!(it.shape, Shape::Wrapper))
            .map(|field| {
                let try_make = Self::field_item(
                    field,
                    Ident::new("try_make", Span::call_site()),
                );
                let value = self.wrapper_raw(field, &raw);
                return quote! {
                    if #try_make(#value).is_err() {
                        return false;
                    }
                };
            });
        return quote! {
            impl #items {
                #[must_use]
                #[inline(always)]
                #konst fn #valid(__raw: #el) -> ::core::primitive::bool {
                    #gaps
                    #(#checks)*
                    return true;
                }
            }
        };
    }

    /// `make` and `fields`, then each field's getter and setter.
    fn ekran_accessors(&self) -> TokenStream {
        let ty = &self.ty;
        let values = self.values_fns();
        let fields = self.fields.iter().enumerate().map(|(index, field)| {
            let getter = self.getter(field);
            let setter = self.setter(index, field);
            return quote! { #getter #setter };
        });
        return quote! {
            impl #ty {
                #values
                #(#fields)*
            }
        };
    }

    /// `#[track_caller]` for a function that builds the record: `NonZero`
    /// storage tests the bits for zero, and a wrapper field's type that
    /// does not vouch for its domain is validated (`construct`). The
    /// `debug_assert!` of the fit proof does not count.
    fn track_write(&self) -> Option<TokenStream> {
        let panics = self.storage.write_panics() || self.has_wrappers();
        return FnAttrs::of(panics, Output::Unmarked).track_caller;
    }

    /// `#[track_caller]` for a function that reads `fields`: a wrapper
    /// field's getter re-checks its bits through the field type's
    /// `within_read` (validation) and panics on `None`.
    fn track_read<'a>(
        fields: impl IntoIterator<Item = &'a Field>
    ) -> Option<TokenStream> {
        let checks = fields
            .into_iter()
            .any(|it| matches!(it.shape, Shape::Wrapper));
        return FnAttrs::of(checks, Output::Unmarked).track_caller;
    }

    /// `make` from the values struct and `fields` back to it.
    fn values_fns(&self) -> Option<TokenStream> {
        if !self.cfg.flags.has(PackedFlag::ValuesStruct) {
            return None;
        }

        let el = &self.el;
        let konst = &self.konst;
        let values = self.names.get(PackedName::Values);
        let make = self.names.get(PackedName::MakeFn);
        let fields = self.names.get(PackedName::FieldsFn);
        let parts = self.fields.iter().map(|field| {
            let name = &field.name;
            return self.encode(field, &quote! { __values.#name });
        });
        let names = self.fields.iter().map(|it| &it.name);
        let construct = self.construct();
        let track_write = self.track_write();
        let track_read = Self::track_read(&self.fields);
        return Some(quote! {
            #[must_use]
            #[inline(always)]
            #track_write
            pub #konst fn #make(__values: #values) -> Self {
                let __raw: #el = #(#parts)|*;
                #construct
            }

            #[must_use]
            #[inline(always)]
            #track_read
            pub #konst fn #fields(self) -> #values {
                return #values {
                    #(#names: Self::#names(self),)*
                };
            }
        });
    }

    /// The field's value, read from its bits.
    fn getter(
        &self,
        field: &Field,
    ) -> TokenStream {
        let Field {
            name,
            vis,
            docs,
            ty,
            ..
        } = field;
        let el = &self.el;
        let konst = &self.konst;
        let self_raw = self.storage.extract(quote! { self.0 });
        let raw = quote! { __raw };
        let lo = Self::amount(field.window.lo);
        let body = match field.shape {
            Shape::Bool => quote! { return ((__raw >> #lo) & 1) != 0; },
            Shape::Primitive(_) => quote! { return (__raw >> #lo) as #ty; },
            Shape::Wrapper => {
                let value = self.wrapper_raw(field, &raw);
                let read =
                    self.published(field, IntegralName::WithinReadFn, value);
                let value = crate::zmachinery::zz_lib::fail_on_none(
                    read,
                    "typekin packed field invariant violated",
                );
                quote! { return #value; }
            }
        };
        let track_caller = Self::track_read([field]);
        return quote! {
            #(#docs)*
            #[must_use]
            #[inline(always)]
            #track_caller
            #vis #konst fn #name(self) -> #ty {
                let __raw: #el = #self_raw;
                #body
            }
        };
    }

    /// The record with the field replaced: its bits cleared, then set.
    fn setter(
        &self,
        index: usize,
        field: &Field,
    ) -> TokenStream {
        let Field {
            name,
            vis,
            docs,
            ty,
            ..
        } = field;
        let el = &self.el;
        let konst = &self.konst;
        let setter = self.names.get(PackedName::Setter(index));
        let self_raw = self.storage.extract(quote! { self.0 });
        let kept =
            Self::mask(ones(repr_bits(self.repr)) & !field.window.mask());
        let value = self.encode(field, &quote! { #name });
        let construct = self.construct();
        let track_caller = self.track_write();
        return quote! {
            #(#docs)*
            #[must_use]
            #[inline(always)]
            #track_caller
            #vis #konst fn #setter(self, #name: #ty) -> Self {
                let __raw: #el = (#self_raw & #kept) | #value;
                #construct
            }
        };
    }

    /// `Record { field: value, .. }` through the getters.
    fn ekran_debug(&self) -> TokenStream {
        if !self.cfg.flags.has(PackedFlag::Debug) {
            return TokenStream::new();
        }

        let ty = &self.ty;
        let text = ty.unraw().to_string();
        let fields = self.fields.iter().map(|field| {
            let name = &field.name;
            let text = name.unraw().to_string();
            return quote! { .field(#text, &Self::#name(*self)) };
        });
        let track_caller = Self::track_read(&self.fields);
        return quote! {
            impl ::core::fmt::Debug for #ty {
                #[inline(always)]
                #track_caller
                fn fmt(
                    &self,
                    __f: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return __f.debug_struct(#text) #(#fields)* .finish();
                }
            }
        };
    }

    // -------------------------------------------------------------------------
    // Proofs

    /// The shared check's message helpers and the step that finds a member
    /// outside a window, with the subset check for the `non_zero` proof,
    /// then one fit proof per wrapper field and the `non_zero` proof, each a
    /// constant rustc evaluates during `cargo check`.
    fn ekran_proofs(&self) -> TokenStream {
        let fits = self
            .fields
            .iter()
            .filter(|it| matches!(it.shape, Shape::Wrapper))
            .map(|field| self.fit_proof(field))
            .collect::<Vec<_>>();
        if fits.is_empty() {
            return TokenStream::new();
        }

        let non_zero = self.non_zero_proof();
        let parts: &[Part] = match non_zero {
            Some(_) => &[
                Part::Messages,
                Part::Outside,
                Part::Subset,
            ],
            None => &[
                Part::Messages,
                Part::Outside,
            ],
        };
        let check = WITHIN.inline(parts);
        let messages = emit_messages();
        return quote! {
            #check

            #messages

            #(#fits)*

            #non_zero
        };
    }

    /// Every value of a wrapper field fits its window: its raw type is at
    /// least as wide, and when wider, its 8-bit table (exact) or else its
    /// form lies in the window's range, read as the field's raw type reads
    /// it.
    fn fit_proof(
        &self,
        field: &Field,
    ) -> TokenStream {
        let raw_type =
            self.published(field, IntegralName::WithinRaw, TokenStream::new());
        let width = field.window.width();
        let w = Self::amount(width);
        let texts = FitTexts::new(self, field);
        let check = self.fit_table(field, &texts);
        let wide = &texts.wide;
        return quote! {
            const _: () = {
                let (__signed, __bits): (::core::primitive::bool, ::core::primitive::u32) = #raw_type;
                if __bits < #w {
                    within_refute(#wide, (false, __bits as ::core::primitive::u128));
                }
                if __bits > #w {
                    #check
                }
            };
        };
    }

    /// A window narrower than 8 bits checks the field type's 8-bit table,
    /// which is exact, where it publishes one; otherwise its form.
    fn fit_table(
        &self,
        field: &Field,
        texts: &FitTexts,
    ) -> TokenStream {
        let width = field.window.width();
        let form = self.fit_form(field, texts);
        if width >= 8 {
            return form;
        }

        let table = self.published(
            field,
            IntegralName::WithinTable,
            TokenStream::new(),
        );
        let head = &texts.head;
        let half = 1i16 << (width - 1);
        let (signed_min, signed_max) = (-half, half - 1);
        let unsigned_max = (1i16 << width) - 1;
        return quote! {
            match #table {
                ::core::option::Option::Some(__table @ _) => {
                    let (lo, hi): (::core::primitive::i16, ::core::primitive::i16) = if __signed {
                        (#signed_min, #signed_max)
                    }
                    else {
                        (0, #unsigned_max)
                    };
                    let mut __index = 0usize;
                    while __index < 256 {
                        let __value: ::core::primitive::i16 = if __signed {
                            __index as ::core::primitive::i16 - 128
                        }
                        else {
                            __index as ::core::primitive::i16
                        };
                        if __table[__index] && (__value < lo || __value > hi) {
                            within_refute(
                                #head,
                                (__value < 0, __value.unsigned_abs() as ::core::primitive::u128),
                            );
                        }
                        __index += 1;
                    }
                }
                ::core::option::Option::None => #form,
            }
        };
    }

    /// The field type's form lies in the window's range, else why it has
    /// none.
    fn fit_form(
        &self,
        field: &Field,
        texts: &FitTexts,
    ) -> TokenStream {
        let form =
            self.published(field, IntegralName::WithinForm, TokenStream::new());
        let why = self.published(
            field,
            IntegralName::WithinNoForm,
            TokenStream::new(),
        );
        let width = field.window.width();
        let FitTexts { head, cannot, .. } = texts;
        let half = ones(width - 1) + 1;
        let (signed_min, signed_max) = (
            Literal::u128_suffixed(half),
            Literal::u128_suffixed(half - 1),
        );
        let unsigned_max = Literal::u128_suffixed(ones(width));
        return quote! {
            match #form {
                ::core::option::Option::Some(__source @ _) => {
                    let (__min, __max): (WithinValue, WithinValue) =
                        if __signed {
                            ((true, #signed_min), (false, #signed_max))
                        }
                        else {
                            ((false, 0u128), (false, #unsigned_max))
                        };
                    if let ::core::option::Option::Some(__outside @ _) =
                        within_outside(__source, __min, __max)
                    {
                        within_refute(#head, __outside)
                    }
                }
                ::core::option::Option::None => within_explain(#cannot, #why),
            }
        };
    }

    /// Some wrapper field excludes zero, so the record's raw value never is:
    /// its table (exact) rejects zero, or, without one, its form has no
    /// piece holding zero.
    fn non_zero_proof(&self) -> Option<TokenStream> {
        if !self.cfg.flags.has(PackedFlag::NonZero) {
            return None;
        }

        let excludes = self
            .fields
            .iter()
            .filter(|it| matches!(it.shape, Shape::Wrapper))
            .map(|field| {
                let raw_type = self.published(
                    field,
                    IntegralName::WithinRaw,
                    TokenStream::new(),
                );
                let form = self.published(
                    field,
                    IntegralName::WithinForm,
                    TokenStream::new(),
                );
                let table = self.published(
                    field,
                    IntegralName::WithinTable,
                    TokenStream::new(),
                );
                let vouched = self.vouched(field);
                return quote! {
                    #vouched && match #table {
                        ::core::option::Option::Some(__table @ _) => {
                            !__table[if #raw_type.0 { 128 } else { 0 }]
                        }
                        ::core::option::Option::None => match #form {
                            ::core::option::Option::Some(__form @ _) => ::core::matches!(
                                within_subset(
                                    (1, &[(0, false, 0, false, 0)]),
                                    __form,
                                    (false, 0),
                                    (false, 0),
                                ),
                                WithinVerdict::Domain(..)
                            ),
                            ::core::option::Option::None => false,
                        },
                    }
                };
            });
        let message = format!(
            "cannot prove non_zero for {}: no field vouched for excludes zero",
            self.ty.unraw(),
        );
        return Some(quote! {
            const _: () = {
                if !(false #(|| #excludes)*) {
                    ::core::panic!(#message);
                }
            };
        });
    }
}

/// The message parts of one field's fit proof: static heads, each followed
/// by its context (ADR 0007).
struct FitTexts {
    /// "F does not fit bits 10..16 of T: value needs more than 6 bits: ",
    /// before a counterexample.
    head: String,
    /// "F does not fit bits 10..20 of T: window wider than the bits of F:
    /// ", before the raw type's width.
    wide: String,
    /// "cannot prove F fits bits 10..16 of T: ", before a reason.
    cannot: String,
}

impl FitTexts {
    fn new(
        maker: &Maker,
        field: &Field,
    ) -> Self {
        let ty = spelled(&field.written);
        let place = format!("{} of {}", field.window.text(), maker.ty.unraw());
        let width = field.window.width();
        let refuted = format!("{ty} does not fit {place}: ");
        let cannot = format!("cannot prove {ty} fits {place}: ");
        return Self {
            head: format!(
                "{refuted}value needs more than {}: ",
                bit_count(width)
            ),
            wide: format!("{refuted}window wider than the bits of {ty}: "),
            cannot,
        };
    }
}

/// The integral core's configuration: `CORE` and the forwarded flags,
/// validated by the generated callback `valid`, and `NonZero` storage that
/// validation also checks, so `try_make` rejects zero whatever the `non_zero`
/// proof says. Unclaimed bits are zero, so every value lies in
/// `0..=claimed`: the `Within` source form.
fn integral_cfg(
    cfg: &Cfg,
    repr: N,
    valid: &Path,
    claimed: u128,
) -> syn::Result<Box<integral::cfg::Cfg>> {
    let mut int = integral::cfg::Cfg::without_konst();
    int.validation.callbacks = vec![parse_quote! { #valid }];
    int.resolve()?;
    int.flags = IntegralFlags::of(CORE);
    // The record's raw integer is no friend: it is no field value.
    int.primitive = &[];
    int.without_of = true;
    for (flag, forwarded) in FORWARDED {
        if cfg.flags.has(*flag) {
            for it in *forwarded {
                int.flags.set(*it, true);
            }
        }
    }
    if cfg.flags.has(PackedFlag::NonZero) {
        int.non_zero = NonZeroPolicy::Require;
        int.validation.require_non_zero(true);
    }
    int.wide.embed(&cfg.wide);
    int.wide.error = cfg.wide.error.clone();
    int.verdict = Some("has unclaimed bits set or an invalid field".into());
    int.opaque = Some(Opaque::Packed);
    int.source_form = Some(Form {
        modulus: 1,
        pieces: vec![
            Piece {
                residue: 0,
                lo: Int::NonNegative(0),
                hi: Int::NonNegative(claimed),
            },
        ],
    });
    int.hide_in = cfg.hide_in.clone();
    // `rt` implements the runtime's base trait on the record: its
    // `try_construct` is the integral core's `try_make`.
    int.embed_rt(cfg.flags.has(PackedFlag::Rt), cfg.wide.rt_path.clone())?;
    int.resolve_domain(Num::Int(repr))?;
    return Ok(Box::new(int));
}

// =============================================================================

pub(crate) struct Cfg {
    repr: Option<N>,
    pub(crate) hide_in: HideIn,
    /// The attribute's identifiers as written ([`HideCfg::written`]).
    written: Written,
    /// `value_name = Ident`: the values struct's name.
    value_name: Option<Ident>,
    /// `konst`, `error` (the error enum of `try_make`), `noun`, `message`,
    /// `rt_path` (where `with = rt` finds the runtime), and `unsafe_code`
    /// (whether the record vouches for its published domain).
    wide: WrapperWide,
    settings: FlagSettings<PackedFlag>,
    flags: PackedFlags,
}

impl std::fmt::Debug for Cfg {
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.debug_struct("PackedCfg").finish_non_exhaustive();
    }
}

impl HideCfg for Cfg {
    fn hide_in(&self) -> &HideIn {
        return &self.hide_in;
    }

    fn human_readable(&self) -> bool {
        return self.flags.has(PackedFlag::HumanReadable);
    }

    fn written(&self) -> &Written {
        return &self.written;
    }
}

impl Parse for Cfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut this = Self {
            repr: None,
            hide_in: HideIn::default(),
            written: Written::of(input),
            value_name: None,
            wide: WrapperWide::default(),
            settings: FlagSettings::default(),
            flags: PackedFlags::default(),
        };
        parse_inner(input, Site::Packed, |key, rest| {
            return this.parse_attr(key, rest);
        })?;
        this.settings.apply(&mut this.flags);
        if let Some((true, span)) = this.settings.flag(PackedFlag::Ord)
            && !this.flags.has(PackedFlag::Eq)
        {
            return span.fail("`ord` needs `eq`");
        }
        if let Some(name) = &this.value_name
            && !this.flags.has(PackedFlag::ValuesStruct)
        {
            return name.fail(
                "`value_name` names the values struct, which `without = \
                values_struct` removes",
            );
        }
        return Ok(this);
    }
}

impl Cfg {
    fn parse_attr(
        &mut self,
        key: Key,
        rest: ParseStream,
    ) -> syn::Result<bool> {
        match key {
            Key::Repr => self.repr = Some(parse_repr(rest)?),
            Key::Konst => {
                let span = rest.span();
                self.wide.konst = rest.parse()?;
                if self.wide.konst == Konst::Read {
                    return span.fail(
                        "`packed` validates through its fields' `try_make` \
                        in every accessor, so `konst = read` would make \
                        nothing `const`; write `konst = none`",
                    );
                }
            }
            Key::ValueName => self.value_name = Some(rest.parse()?),
            Key::Error
            | Key::Noun
            | Key::Message
            | Key::RtPath
            | Key::UnsafeCode => {
                return self.wide.parse_attr(key, rest);
            }
            Key::With | Key::Without => {
                reject_integral_flags(rest)?;
                self.settings.parse(rest, key == Key::With)?;
            }
            // `parse_inner` names every other key at `Site::Packed`.
            _ => return Ok(false),
        }
        return Ok(true);
    }

    /// The required `repr`.
    fn repr(&self) -> syn::Result<N> {
        return match self.repr {
            Some(repr) => Ok(repr),
            None => Span::call_site()
                .fail("`packed` requires `repr = u8 | u16 | u32 | u64 | u128`"),
        };
    }

    /// The span of an explicit setting of `flag`, else the call site.
    fn explicit_span(
        &self,
        flag: PackedFlag,
    ) -> Span {
        return self
            .settings
            .flag(flag)
            .map_or_else(Span::call_site, |(_, span)| span);
    }
}

/// A fixed-width unsigned integer: the layout must not depend on sign or
/// target.
fn parse_repr(input: ParseStream) -> syn::Result<N> {
    let name: Ident = input.parse()?;
    return match N::of(&name.to_string()) {
        Some(N::USIZ) => name.fail(
            "`packed` needs a fixed-width `repr`; the width of `usize` \
            depends on the target",
        ),
        Some(repr) if repr.is_signed() => {
            name.fail("`packed` needs an unsigned `repr`")
        }
        Some(repr) => Ok(repr),
        None => name.fail("`repr` takes `u8`, `u16`, `u32`, `u64`, or `u128`"),
    };
}

/// An integral flag `packed` does not take fails by name, before the
/// generic "unknown flag".
fn reject_integral_flags(input: ParseStream) -> syn::Result<()> {
    let fork = input.fork();
    for ident in one_or_list::<Ident>(&fork)? {
        let name = ident.to_string();
        if PackedFlag::of(&name).is_none() && IntegralFlag::of(&name).is_some()
        {
            return ident.fail(format!("`packed` does not support `{name}`"));
        }
    }
    return Ok(());
}

// =============================================================================

/// What `packed`'s names derive from: the record and its fields.
pub(crate) struct PackedOwner {
    ty: Ident,
    fields: Vec<Ident>,
}

/// A name `packed` generates.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum PackedName {
    /// `{Type}Values`: the values struct; `value_name` chooses it.
    Values,
    /// `make`: the constructor from the values struct.
    MakeFn,
    /// `fields`: the values struct of a record.
    FieldsFn,
    /// `fields_valid`: the validation of raw ingress, on the carrier.
    ValidFn,
    /// `with_{field}`: the setter of field `index`.
    Setter(usize),
}

impl NameKey for PackedName {
    type Owner = PackedOwner;

    fn default_name(
        self,
        owner: &PackedOwner,
    ) -> String {
        return match self {
            Self::Values => format!("{}Values", owner.ty.unraw()),
            Self::MakeFn => "make".to_string(),
            Self::FieldsFn => "fields".to_string(),
            Self::ValidFn => "fields_valid".to_string(),
            Self::Setter(index) => {
                format!("with_{}", owner.fields[index].unraw())
            }
        };
    }

    fn default_span(
        self,
        owner: &PackedOwner,
    ) -> Span {
        return match self {
            Self::Values => owner.ty.span(),
            Self::MakeFn | Self::FieldsFn | Self::ValidFn | Self::Setter(_) => {
                Span::call_site()
            }
        };
    }
}

pub(crate) type PackedFlags = Flags<PackedFlag>;

/// A `packed` `with`/`without` flag.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum PackedFlag {
    Debug,
    Eq,
    Hash,
    ValuesStruct,
    HumanReadable,
    NonZero,
    Ord,
    Rt,
    Serde,
}

impl Flag for PackedFlag {
    const ROWS: &'static [FlagRow<Self>] = &[
        FlagRow::on(Self::Debug, "debug"),
        FlagRow::on(Self::Eq, "eq"),
        FlagRow::on(Self::Hash, "hash"),
        FlagRow::on(Self::ValuesStruct, "values_struct"),
        FlagRow::off(Self::HumanReadable, "human_readable"),
        FlagRow::off(Self::NonZero, "non_zero"),
        FlagRow::off(Self::Ord, "ord"),
        FlagRow::off(Self::Rt, "rt"),
        FlagRow::off(Self::Serde, "serde"),
    ];

    fn index(self) -> u32 {
        return self as u32;
    }
}

// Every row of `ROWS` is at its variant's index.
const _: () = {
    let rows = <PackedFlag as Flag>::ROWS;
    let mut index = 0;
    while index < rows.len() {
        assert!(rows[index].flag as usize == index);
        index += 1;
    }
};
