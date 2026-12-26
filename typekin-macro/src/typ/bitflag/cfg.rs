use std::collections::BTreeSet;

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use syn::bracketed;
use syn::ext::IdentExt as _;
use syn::parse::{
    Parse,
    ParseStream,
    Parser,
};

use crate::typ::bitflag::methods::SerdeRepr;
use crate::typ::integral;
use crate::typ::integral::cfg::{
    Storage,
    TypeWide,
};
use crate::typ::integral::flags::IntegralFlag;
use crate::typing::marker_tree;
use crate::zmachinery::carrier::items_name;
use crate::zmachinery::flags::{
    Flag,
    FlagRow,
    FlagSettings,
    Flags,
};
use crate::zmachinery::friend::{
    BITFLAG_ROOT,
    Capability,
    Declaration,
    Friend,
};
use crate::zmachinery::hide::{
    HideCfg,
    HideIn,
    Written,
};
use crate::zmachinery::lib as zz;
use crate::zmachinery::lib::{
    Key,
    Named,
};
use crate::zmachinery::names::NameKey;
use crate::zmachinery::runner::{
    self,
    MkErr,
    MySpanned,
};
use crate::zmachinery::values::N;

pub(crate) struct Cfg {
    pub(crate) friends: BTreeSet<Friend>,
    pub(crate) bit: BitFlags,
    /// `serde = ...`; `None`: no bitflag serde impls.
    pub(crate) serde: Option<SerdeRepr>,
    pub(crate) int: Box<integral::cfg::Cfg>,
    pub(crate) tree: Option<marker_tree::Cfg>,
    pub(crate) repr: Option<N>,
    /// `konst`, `unsafe_code`, `noun`, `message`, and `external_path`, forwarded
    /// to the value type.
    pub(crate) wide: TypeWide,
    settings: FlagSettings<BitFlag>,
    /// `value_name = Ident`: the value type's name.
    pub(crate) value_name: Option<Ident>,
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
            wide: TypeWide::default(),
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
        this.int.const_validation_required = true;
        // The nested integral emits into the root's module, hidden or not.
        this.int.hide_in = this.hide_in.clone();
        // The root's `external` and `external_path` are the value type's.
        this.int.embed_facet(
            this.bit.has(BitFlag::External),
            this.wide.external_path.take(),
        )?;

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
            | Key::ExternalPath => return self.wide.parse_attr(attr, rest),
            Key::Repr => {
                let repr: Ident = rest.parse()?;
                self.repr = N::of(&repr.to_string());
                if self.repr.is_none() {
                    return repr.fail("repr must be a Rust numeric type");
                }
            }
            Key::With => self.settings.parse(rest, true)?,
            Key::Without => self.settings.parse(rest, false)?,
            Key::Friend => {
                BITFLAG_ROOT.parse_into(
                    &mut self.friends,
                    Declaration::Friend,
                    rest,
                )?;
            }
            Key::Mapped => {
                BITFLAG_ROOT.parse_into(
                    &mut self.friends,
                    Declaration::Mapped,
                    rest,
                )?;
            }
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
/// default overlay, resolved, without `produce`,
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
    if !int.overlay.is_default() {
        return content.span().fail(
            "bitflag integral configuration only supports the default overlay",
        );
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
    if let Some((_, span)) = int.explicit_flag(IntegralFlag::External) {
        return span.fail(
            "`external` belongs on the bitflag root, not in integral = [..]",
        );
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
    /// `__FlagToken`: the root protocol's seal under `with = external` (ADR 0038).
    Token,
    /// `{Enum}Value`: the value type; `value_name` chooses it.
    Value,
    /// `{Enum}Items`: the enum's carrier, beside it (ADR 0026).
    Items,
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
                format!("conv_{}", runner::snake_case_of(&owner.to_string()))
            }
            Self::Value => format!("{}Value", owner.unraw()),
            Self::Items => items_name(&owner.unraw().to_string()),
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
            | Self::Items => Span::call_site(),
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
    External,
}

impl Flag for BitFlag {
    const ROWS: &'static [FlagRow<Self>] = &[
        FlagRow::on(Self::Hash, "hash"),
        FlagRow::on(Self::Debug, "debug"),
        FlagRow::on(Self::MakeValue, "make_value"),
        FlagRow::off(Self::Display, "display"),
        FlagRow::off(Self::HumanReadable, "human_readable"),
        FlagRow::on(Self::External, "external"),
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
