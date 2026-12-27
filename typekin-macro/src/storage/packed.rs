//! Several small values in one integer.
//!
//! ```text
//! #[typekin::packed(repr = u16)]
//! struct Header {
//!     #[bits(0..8)]
//!     data: u8,
//!     #[bits(8..14)]
//!     version: Version,
//!     #[bit(15)]
//!     sealed: bool,
//! }
//! ```
//!
//! This becomes a struct with a single `u16`. Each field is a part of its bits.
//! Bit 0 is the lowest one. There is a method to read each field, such as
//! `version()`, and one that returns a changed copy, such as `with_version(…)`.
//!
//! - **Fields that don't fit** are an error. A `Version` with `domain = ..64`
//!   fits into 6 bits, but with `..=64` it doesn't. The compiler finds that
//!   out, because only it can see both types.
//! - **Bits without a field**, such as bit 14 here, must always be 0. So two
//!   values are equal if their integers are equal.
//! - **Checks:** values that you put in are already valid, so `make` and
//!   `with_…` don't have to check them. `try_make` takes any integer, so it
//!   checks all fields.
//!
//! `integral` writes everything that is not about fields, such as `try_make`,
//! `raw`, `Hash` and Serde.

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

use crate::domain::syntax::Function;
use crate::domain::within::{
    Form,
    Opaque,
    Piece,
};
use crate::typ::integral;
use crate::typ::integral::cfg::{
    NonZeroPolicy,
    TypeWide,
};
use crate::typ::integral::flags::{
    IntegralFlag,
    IntegralFlags,
    IntegralName,
};
use crate::typ::integral::storage::StoragePlan;
use crate::typing::marker_tree;
use crate::zmachinery::carrier::path_of;
use crate::zmachinery::facet::base::Facet;
use crate::zmachinery::flags::{
    Flag,
    FlagRow,
    FlagSettings,
    Flags,
};
use crate::zmachinery::hide::{
    Envelope,
    HideCfg,
    HideIn,
    Hideable,
    Written,
    anchor_type,
};
use crate::zmachinery::lib::{
    Check,
    Failure,
    FnAttrs,
    ItemAttr,
    Key,
    Konst,
    Konsts,
    NUMERIC_LINTS,
    Named as _,
    OnInvalid,
    Output,
    Site,
    StdTrait,
    Validation,
    check_attributes,
    derive_attr,
    in_order,
    lint_scope,
    one_or_list,
    panic_with,
    parse_inner,
    peeled,
    reject_generics,
    unwrap_or_panic,
};
use crate::zmachinery::names::{
    ItemName,
    NameKey,
    Names,
    ResolvedNames,
};
use crate::zmachinery::quote::{
    quote,
    quote_spanned,
};
use crate::zmachinery::runner::{
    MkErr,
    spelled,
};
use crate::zmachinery::values::{
    F,
    Int,
    N,
    Num,
    Width,
};

/// The error for anything that is not such a struct.
const SHAPE: &str = "`packed` needs a non-generic struct with named fields";

/// The attributes that say where a field is. Besides them, only documentation
/// is allowed on a field. The fields are gone after this, so any other
/// attribute would be lost.
const BITS: &str = "bits";
const BIT: &str = "bit";
const POSITIONS: [&str; 2] = [
    BITS,
    BIT,
];
/// The error if there is none of them, or more than one.
const POSITION: &str = "each field needs one `#[bits(..)]` or `#[bit(..)]`";

/// Derives that you can write yourself, and the flag that turns off ours.
const ITEM_ATTRS: [(ItemAttr, PackedFlag); 6] = [
    (ItemAttr::Derive(StdTrait::Debug), PackedFlag::Debug),
    (ItemAttr::Derive(StdTrait::Eq), PackedFlag::Eq),
    (ItemAttr::Derive(StdTrait::Hash), PackedFlag::Hash),
    (ItemAttr::Derive(StdTrait::Ord), PackedFlag::Ord),
    (ItemAttr::Derive(StdTrait::PartialEq), PackedFlag::Eq),
    (ItemAttr::Derive(StdTrait::PartialOrd), PackedFlag::Ord),
];

/// The type that needs only one bit.
const BOOL: &str = "bool";

/// A primitive can also be written as `core::primitive::u8`.
const PRIMITIVE_ROOTS: [&str; 2] = [
    "core",
    "std",
];
const PRIMITIVE_MODULE: &str = "primitive";

/// Types that get their own error message.
const FLOATS: [&str; 2] = [
    "f16",
    "f128",
];
const TEXT: &str = "String";

/// What `integral` has to generate for each of our flags.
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

/// The start: turns the struct and its settings into code.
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

/// The struct with the attribute. Anything else is an error.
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

/// The bits of a field, from `lo` up to but not including `hi`.
#[derive(Clone, Copy, Debug)]
struct Window {
    lo: u32,
    hi: u32,
    /// Whether it was written as `#[bit(9)]`.
    single: bool,
}

impl Window {
    /// How many bits it has.
    fn width(self) -> u32 {
        return self.hi - self.lo;
    }

    /// An integer in which only these bits are 1.
    fn mask(self) -> u128 {
        return ones(self.width()) << self.lo;
    }

    /// Whether both have a bit in common.
    fn overlaps(
        self,
        that: Self,
    ) -> bool {
        return self.lo < that.hi && that.lo < self.hi;
    }

    /// For error messages: `bit 9` or `bits 10..16`.
    fn text(self) -> String {
        return window_text(self.single, self.lo.into(), self.hi.into());
    }

    /// For error messages: `exceeds` for one bit, `exceed` for several.
    fn agree(
        self,
        verb: &str,
    ) -> String {
        return agree(self.single, verb);
    }
}

/// For error messages: `bit 9` or `bits 10..16`.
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

/// For error messages: `exceeds` for one bit, `exceed` for several.
fn agree(
    single: bool,
    verb: &str,
) -> String {
    return match single {
        true => format!("{verb}s"),
        false => verb.to_string(),
    };
}

/// An integer in which the lowest bits are 1.
fn ones(bits: u32) -> u128 {
    return match bits {
        128 => u128::MAX,
        _ => (1u128 << bits) - 1,
    };
}

/// An integer in which all bits that belong to a field are 1.
fn claimed(fields: &[Field]) -> u128 {
    return fields.iter().fold(0, |it, field| it | field.window.mask());
}

/// The fields as text, such as `#[bits(0..8)] data: u8, #[bit(9)] sealed:
/// bool`. The type publishes this.
fn fields_dsl(fields: &[Field]) -> String {
    let fields = fields.iter().map(|it| {
        let Window { lo, hi, single } = it.window;
        let window = match single {
            true => format!("{BIT}({lo})"),
            false => format!("{BITS}({lo}..{hi})"),
        };
        return format!("#[{window}] {}: {}", it.name, spelled(&it.written));
    });
    return fields.collect::<Vec<_>>().join(", ");
}

/// For error messages: `1 bit` or `2 bits`.
fn bit_count(bits: u32) -> String {
    return match bits {
        1 => "1 bit".to_string(),
        _ => format!("{bits} bits"),
    };
}

/// What kind of type a field has.
#[derive(Clone, Copy, Debug)]
enum Shape {
    /// A `bool`, which has one bit.
    Bool,
    /// A primitive. It must have exactly as many bits as its type.
    Primitive(N),
    /// A typekin type. It can have fewer bits than its primitive, if all of its
    /// values fit.
    Backed,
}

/// A field.
struct Field {
    name: Ident,
    vis: Visibility,
    docs: Vec<Attribute>,
    /// The type as the generated code has to write it. The path can differ if
    /// the code is in another module.
    ty: Type,
    /// The type as you wrote it, for error messages.
    written: Type,
    shape: Shape,
    window: Window,
}

impl Field {
    /// Whether it has a typekin type.
    fn is_backed(&self) -> bool {
        return matches!(self.shape, Shape::Backed);
    }
}

/// Reads all fields. It is an error if two of them share a bit.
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

/// The visibility of the field's methods. It is that of the field. If the code
/// is in another module (`hidden`), a private field needs `pub(super)`, so that
/// you can still use it.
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

/// Finds the attribute with the bits of a field.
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

/// Reads this attribute, and checks that the bits exist.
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
    return Ok(Window {
        lo: lo as u32,
        hi: end as u32,
        single,
    });
}

/// Reads the 9 of `#[bit(9)]`. Returns the start, the end and the text.
fn parse_bit(input: ParseStream) -> syn::Result<(u128, u128, String)> {
    let bit = input.parse::<LitInt>()?.base10_parse::<u64>()?;
    let bit = u128::from(bit);
    return Ok((bit, bit + 1, bit.to_string()));
}

/// The same for `#[bits(0..8)]` or `#[bits(0..=7)]`.
fn parse_range(input: ParseStream) -> syn::Result<(u128, u128, String)> {
    let lo = u128::from(input.parse::<LitInt>()?.base10_parse::<u64>()?);
    let inclusive = input.peek(Token![..=]);
    if inclusive {
        input.parse::<Token![..=]>()?;
    }
    else {
        input.parse::<Token![..]>()?;
    }
    let hi = u128::from(input.parse::<LitInt>()?.base10_parse::<u64>()?);
    return Ok(match inclusive {
        true => (lo, hi + 1, format!("{lo}..={hi}")),
        false => (lo, hi, format!("{lo}..{hi}")),
    });
}

/// How many bits the primitive has.
fn repr_bits(repr: N) -> u32 {
    return repr.bits_for_pointer_width(Width::W64);
}

/// The name of the type if it could be a primitive: `u8` or
/// `core::primitive::u8`.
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

/// Finds out what kind of type a field has. A `bool` or a primitive must have
/// the right number of bits.
fn shape_of(
    ty: &Type,
    window: Window,
    span: Span,
) -> syn::Result<Shape> {
    let Type::Path(path) = peeled(ty)
    else {
        return ty.fail(
            "packed fields are `bool`, fixed-width primitive integers, or \
            typekin integer types",
        );
    };
    let Some(name) = primitive_name(path)
    else {
        return Ok(Shape::Backed);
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
                "`{text}` needs exactly {bits} bits; use a typekin type with a \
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
    return Ok(Shape::Backed);
}

// =============================================================================

/// Everything that is needed to write the code.
struct Maker {
    cfg: Box<Cfg>,
    ty: Ident,
    /// The primitive that holds the bits, such as `u16`.
    el: N,
    fields: Vec<Field>,
    names: ResolvedNames<PackedName>,
    /// The names that `integral` uses. The fields can be typekin types, so they
    /// have the same methods.
    integral: ResolvedNames<IntegralName>,
    storage: StoragePlan,
    int: Box<integral::cfg::Cfg>,
    /// `const` for the methods, or nothing.
    konst: Option<TokenStream>,
    /// `const` for the function that checks an integer, or nothing. It is also
    /// `const` if a constant needs it.
    valid_konst: Option<TokenStream>,
    /// The path of the helper type, which holds that function.
    items: TokenStream,
}

impl Maker {
    /// Prepares names and settings.
    fn new(
        cfg: Box<Cfg>,
        ty: Ident,
        el: N,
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
        if non_zero && !fields.iter().any(Field::is_backed) {
            return cfg.explicit_span(PackedFlag::NonZero).fail(
                "`non_zero` needs a field whose type can exclude zero; `bool` \
                and primitive fields admit zero",
            );
        }
        let valid = names.get(PackedName::ValidFn);
        let int =
            integral_cfg(&cfg, el, &parse_quote! { #items::#valid }, &fields)?;
        let konst = Konst::konst(int.konst_for(&[Konsts::Value]));
        let valid_konst = Konst::konst(
            int.try_make_konst()
                || int.konst_for(&[Konsts::Value])
                || int.helper_konst(),
        );
        let this = Self {
            el,
            storage: StoragePlan::new(el, non_zero),
            cfg,
            ty,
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

    /// Stops the build if a field is called like a generated method, for
    /// example `raw` or `make`.
    fn reject_collisions(&self) -> syn::Result<()> {
        let mut taken = vec![
            "try_make".to_string(),
            self.integral.get(IntegralName::RawFn).to_string(),
        ];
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

    /// The derives of the struct.
    fn attributes(&self) -> TokenStream {
        let derive_clone = self.cfg.wide.konst.derive_clone();
        let derive_comparisons = self.int.derive_comparisons(false);
        let derive_copy = derive_attr(quote! { ::core::marker::Copy });
        return quote! {
            #[repr(transparent)]
            #derive_copy
            #derive_clone
            #derive_comparisons
        };
    }

    /// All generated code but the struct itself, and the names of the error
    /// types, which have to be exported if the code is in another module.
    fn ekran(
        self,
        envelope: &Envelope,
    ) -> syn::Result<(TokenStream, Vec<ItemName>)> {
        let visibility = envelope.beside();
        let values = self.ekran_values(&visibility);
        // This must be written first, because `integral` takes the settings
        // below.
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

    /// A number of bits, as code.
    fn amount(value: u32) -> Literal {
        return Literal::u32_unsuffixed(value);
    }

    /// An integer as code, written as `0xff`.
    fn mask(value: u128) -> LitInt {
        return LitInt::new(&format!("{value:#x}"), Span::call_site());
    }

    /// The code that takes the bits of a field out of the integer.
    fn bits(
        &self,
        field: &Field,
        raw: &TokenStream,
    ) -> TokenStream {
        let lo = Self::amount(field.window.lo);
        let ones = Self::mask(ones(field.window.width()));
        return quote! { ((#raw >> #lo) & #ones) };
    }

    /// A function of the field's type, such as `Version::try_make`. If the type
    /// has no such function, the error points to the field.
    fn field_item(
        field: &Field,
        mut item: Ident,
    ) -> TokenStream {
        let ty = &field.ty;
        let span = ty.span();
        item.set_span(item.span().located_at(span));
        return quote_spanned! {span=> <#ty>::#item };
    }

    /// What the field's type publishes about its values. If it publishes
    /// nothing, the error points to the field.
    fn field_kin(
        &self,
        field: &Field,
    ) -> TokenStream {
        let ty = &field.ty;
        let kin = Facet::proof(self.int.facet.as_ref(), "IntKin");
        return quote_spanned! {ty.span()=> <#ty as #kin> };
    }

    /// The code that turns the bits of a field back into the primitive of its
    /// type. Negative numbers need care: -1 has the bits `1111`, and has to
    /// become `11111111` again.
    fn backed_raw(
        &self,
        field: &Field,
        raw: &TokenStream,
    ) -> TokenStream {
        let bits = self.bits(field, raw);
        let pad = Self::amount(repr_bits(self.el) - field.window.width());
        let signed = self.el.signed();
        let kin = self.field_kin(field);
        return quote! {
            if const { #kin::DOMAIN.signed() } {
                (((#bits << #pad) as #signed) >> #pad) as _
            }
            else {
                #bits as _
            }
        };
    }

    /// The code that makes the value of a field and checks it.
    fn try_field(
        field: &Field,
        value: TokenStream,
    ) -> TokenStream {
        let try_make =
            Self::field_item(field, Ident::new("try_make", Span::call_site()));
        return quote! { #try_make(#value) };
    }

    /// The same, but it panics if the value is not valid. That can't happen,
    /// because the integer was checked before.
    fn read_field(
        field: &Field,
        value: TokenStream,
    ) -> TokenStream {
        let message = "typekin packed field invariant violated";
        let read = Self::try_field(field, value);
        return unwrap_or_panic(read, message);
    }

    /// Whether all fields have a type that promises that its published domain
    /// is right. This is one constant for all fields, because then the compiler
    /// can optimize `make` better.
    fn all_vouched(&self) -> TokenStream {
        let vouched = self.backed_fields().map(|field| {
            let kin = self.field_kin(field);
            return quote! { #kin::DOMAIN.is_vouched() };
        });
        return quote! { const { true #(&& #vouched)* } };
    }

    /// The code that puts the value of a field into its place. The bits above
    /// it must not change. A negative number has ones there, so they are
    /// removed. The same is done for types that don't promise anything about
    /// their values.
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
            Shape::Backed => {
                let raw = Self::field_item(
                    field,
                    self.integral.get(IntegralName::RawFn),
                );
                let kin = self.field_kin(field);
                let ones = Self::mask(ones(field.window.width()));
                quote! {
                    ({
                        let __bits = #raw(#value) as #el;
                        if const { #kin::DOMAIN.signed() || !#kin::DOMAIN.is_vouched() } {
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

    /// The code that makes the struct from `__raw`. Only debug builds check it
    /// again. If the type of a field promises nothing, release builds check it
    /// too.
    fn construct(&self) -> TokenStream {
        let valid: Path = {
            let (items, valid) =
                (&self.items, self.names.get(PackedName::ValidFn));
            parse_quote! { #items::#valid }
        };
        let messages = self.int.messages(&self.ty, Num::Int(self.el));
        let zero = messages.panic(Failure::Zero);
        let storage = self.storage.storage_expression(quote! { __raw }, &zero);
        let violated = "typekin packed record invariant violated";
        let built = Validation::new(
            None,
            core::slice::from_ref(&valid),
            &quote! { __raw },
        )
        .construct(
            Check::DebugOnly(violated),
            OnInvalid::Panic(violated.to_string()),
            quote! { Self(#storage) },
        );
        if !self.fields.iter().any(Field::is_backed) {
            return built;
        }
        let vouched = self.all_vouched();
        let panic = panic_with(&messages.panic(Failure::Value));
        return quote! {
            if !#vouched && !#valid(__raw) {
                #panic
            }
            #built
        };
    }

    /// The fields with a typekin type.
    fn backed_fields(&self) -> impl Iterator<Item = &Field> {
        return self.fields.iter().filter(|it| it.is_backed());
    }

    // -------------------------------------------------------------------------
    // Emitters

    /// The struct with all fields as ordinary values, such as `HeaderValues`.
    /// `make` takes it, and `fields` returns it.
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

    /// The function that checks an integer: bits without a field must be 0, and
    /// all others must be valid values.
    fn ekran_validator(&self) -> TokenStream {
        let el = &self.el;
        let items = &self.items;
        let valid = self.names.get(PackedName::ValidFn);
        let konst = &self.valid_konst;
        let raw = quote! { __raw };
        let unclaimed = ones(repr_bits(self.el)) & !claimed(&self.fields);
        let gaps = (unclaimed != 0).then(|| {
            let unclaimed = Self::mask(unclaimed);
            quote! {
                if __raw & #unclaimed != 0 {
                    return false;
                }
            }
        });
        let checks = self.backed_fields().map(|field| {
            let value = self.backed_raw(field, &raw);
            let check = Self::try_field(field, value);
            return quote! {
                if #check.is_err() {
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

    /// All methods for the fields.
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

    /// `#[track_caller]` for methods that make the struct, if they can panic.
    fn track_write(&self) -> Option<TokenStream> {
        let panics = self.storage.write_panics()
            || self.fields.iter().any(Field::is_backed);
        return FnAttrs::of(panics, Output::Unmarked).track_caller;
    }

    /// The same for methods that read a field.
    fn track_read<'a>(
        fields: impl IntoIterator<Item = &'a Field>
    ) -> Option<TokenStream> {
        let checks = fields.into_iter().any(Field::is_backed);
        return FnAttrs::of(checks, Output::Unmarked).track_caller;
    }

    /// `make` and `fields`.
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

    /// The method that reads a field.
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
            Shape::Backed => {
                let value = self.backed_raw(field, &raw);
                let read = Self::read_field(field, value);
                quote! { return #read; }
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

    /// The method that returns a copy with a new value for one field:
    /// `with_version(…)`.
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
        let kept = Self::mask(ones(repr_bits(self.el)) & !field.window.mask());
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

    /// `Debug`. It shows the fields, not the integer.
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

    /// The proofs that all fields fit, and for `non_zero`. They are constants,
    /// so `cargo check` already finds errors.
    fn ekran_proofs(&self) -> TokenStream {
        let mut fits = self
            .backed_fields()
            .map(|field| self.fit_proof(field))
            .collect::<TokenStream>();
        if !fits.is_empty() {
            fits.extend(self.non_zero_proof());
        }
        return fits;
    }

    /// The proof that every value of a field's type fits into its bits.
    fn fit_proof(
        &self,
        field: &Field,
    ) -> TokenStream {
        let kin = self.field_kin(field);
        let width = Self::amount(field.window.width());
        let FitTexts { head, wide, cannot } = FitTexts::new(self, field);
        let within = Facet::internal(self.int.facet.as_ref(), "int_within");
        return quote! {
            const _: () = #within::assert_window(
                &#kin::DOMAIN, #width, (#head, #wide, #cannot),
            );
        };
    }

    /// The proof that the integer is never 0. For that, one field is enough
    /// whose type doesn't allow 0.
    fn non_zero_proof(&self) -> Option<TokenStream> {
        if !self.cfg.flags.has(PackedFlag::NonZero) {
            return None;
        }

        let within = Facet::internal(self.int.facet.as_ref(), "int_within");
        let excludes = self.backed_fields().map(|field| {
            let kin = self.field_kin(field);
            return quote! { #within::excludes_zero(&#kin::DOMAIN) };
        });
        let message = format!(
            "cannot prove non_zero for {}: no field is proven to exclude zero",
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

/// The error messages of that proof. The compiler adds the details at the end
/// (ADR 0007).
struct FitTexts {
    /// If a value doesn't fit.
    head: String,
    /// If the field has more bits than its type.
    wide: String,
    /// If it can't be proven.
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

/// The settings for `integral`, which writes the rest. For it, this is an
/// integer that is checked by one function.
fn integral_cfg(
    cfg: &Cfg,
    repr: N,
    valid: &Path,
    fields: &[Field],
) -> syn::Result<Box<integral::cfg::Cfg>> {
    let mut int = integral::cfg::Cfg::without_konst();
    int.validation.callbacks = vec![Function::new(valid.clone())];
    int.resolve()?;
    int.flags = IntegralFlags::of(&[]);
    // An ordinary integer is not a friend, because it could be anything.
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
    int.domain_dsl = Some(fields_dsl(fields));
    int.opaque = Some(Opaque::Packed);
    int.source_form = Some(Form {
        modulus: 1,
        pieces: vec![
            Piece {
                residue: 0,
                lo: Int::NonNegative(0),
                hi: Int::NonNegative(claimed(fields)),
            },
        ],
    });
    int.hide_in = cfg.hide_in.clone();
    // With `external`, the facet crate's trait for all types is implemented
    // too.
    int.embed_facet(
        cfg.flags.has(PackedFlag::External),
        cfg.wide.external_path.clone(),
    )?;
    int.resolve_domain(Num::Int(repr))?;
    return Ok(Box::new(int));
}

// =============================================================================

/// All settings of a packed type.
pub(crate) struct Cfg {
    /// `repr = …`: the integer that holds the bits.
    repr: Option<N>,
    /// The generated code goes into a private module of its own. This is always
    /// on. Only typekin's own tests can turn it off.
    pub(crate) hide_in: HideIn,
    /// All names in the attribute, as you wrote them.
    written: Written,
    /// `value_name = …`: the name of the struct with the values.
    value_name: Option<Ident>,
    /// Settings that `integral` also knows, such as `konst` and `error`.
    wide: TypeWide,
    /// Everything written in `with` and `without`.
    settings: FlagSettings<PackedFlag>,
    /// Which flags are on, with the defaults.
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
            wide: TypeWide::default(),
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
    /// Reads one setting. `false` if it is not known here.
    fn parse_attr(
        &mut self,
        key: Key,
        rest: ParseStream,
    ) -> syn::Result<bool> {
        match key {
            Key::Repr => self.repr = Some(parse_repr(rest)?),
            Key::ValueName => self.value_name = Some(rest.parse()?),
            Key::Konst
            | Key::Error
            | Key::Noun
            | Key::Message
            | Key::ExternalPath
            | Key::UnsafeCode => {
                return self.wide.parse_attr(key, rest);
            }
            Key::With | Key::Without => {
                reject_integral_flags(rest)?;
                self.settings.parse(rest, key == Key::With)?;
            }
            // The caller writes the error for unknown settings.
            _ => return Ok(false),
        }
        return Ok(true);
    }

    /// The integer that holds the bits. It is an error if you didn't write one.
    fn repr(&self) -> syn::Result<N> {
        return match self.repr {
            Some(repr) => Ok(repr),
            None => Span::call_site()
                .fail("`packed` requires `repr = u8 | u16 | u32 | u64 | u128`"),
        };
    }

    /// Where a flag was written, for errors.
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

/// Reads the integer. It must be unsigned, and have the same size on every
/// computer.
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

/// A better error message for flags that only `integral` has.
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

/// What the names are made of: the type and its fields.
pub(crate) struct PackedOwner {
    ty: Ident,
    fields: Vec<Ident>,
}

/// The names of generated items.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum PackedName {
    /// `HeaderValues` for a type `Header`. `value_name` can change it.
    Values,
    /// `make`: makes the struct from its values.
    MakeFn,
    /// `fields`: returns its values.
    FieldsFn,
    /// `fields_valid`: the function that checks an integer.
    ValidFn,
    /// `with_version` for a field `version`.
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

/// Which flags are on.
pub(crate) type PackedFlags = Flags<PackedFlag>;

/// Everything that can be in `with = …` and `without = …`.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum PackedFlag {
    Debug,
    Eq,
    Hash,
    /// The struct with the values, and with it `make` and `fields`.
    ValuesStruct,
    /// Leaves out the `__` in front of generated names, so that the generated
    /// code is easier to read.
    HumanReadable,
    /// The integer is never 0. So an `Option` of the type needs no extra space.
    NonZero,
    Ord,
    /// Uses the traits of the facet crate.
    External,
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
        FlagRow::on(Self::External, "external"),
        FlagRow::off(Self::Serde, "serde"),
    ];

    fn index(self) -> u32 {
        return self as u32;
    }
}

in_order!(<PackedFlag as Flag>::ROWS, flag);
