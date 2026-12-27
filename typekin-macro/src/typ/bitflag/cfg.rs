//! The settings of `#[typekin::bitflag]`.
//!
//! A bitflag has two types: the enum with the flags, and the value type, which
//! is a set of flags. The value type is an ordinary integer type. Its settings
//! are in `integral = […]`, and `integral::cfg` reads them. Only a few of them
//! make no sense for flags and are rejected here.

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
    in_order,
};
use crate::zmachinery::names::NameKey;
use crate::zmachinery::runner::{
    self,
    MkErr,
    MySpanned,
};
use crate::zmachinery::values::N;

/// All settings of a bitflag.
pub(crate) struct Cfg {
    /// Types whose bits can be combined with a flag, as in `flag | friend`.
    pub(crate) friends: BTreeSet<Friend>,
    pub(crate) bit: BitFlags,
    /// How Serde writes the flags. `None` without `serde = …`.
    pub(crate) serde: Option<SerdeRepr>,
    /// The settings of the value type.
    pub(crate) int: Box<integral::cfg::Cfg>,
    /// `tree = …`: marker types that are generated too.
    pub(crate) tree: Option<marker_tree::Cfg>,
    /// `repr = …`: the integer that holds the bits.
    pub(crate) repr: Option<N>,
    /// Settings that are written once but count for both types, such as
    /// `konst`.
    pub(crate) wide: TypeWide,
    /// Everything written in `with` and `without`.
    settings: FlagSettings<BitFlag>,
    /// `value_name = …`: the name of the value type.
    pub(crate) value_name: Option<Ident>,
    /// The generated code goes into a private module of its own. This is always
    /// on. Only typekin's own tests can turn it off.
    pub(crate) hide_in: HideIn,
    /// All names in the attribute, as you wrote them.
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
        // Without `integral = […]`, this is the same as an empty one.
        if !nested {
            *this.int = parse_integral.parse2(TokenStream::new())?;
        }

        this.reject_nested_serde()?;

        this.int.wide.embed(&this.wide);
        // Each flag becomes a constant of the value type. So the validation
        // must work in constants, whatever `konst` says.
        this.int.const_validation_required = true;
        // The code of both types is in the same module.
        this.int.hide_in = this.hide_in.clone();
        // `external` counts for both types.
        this.int.embed_facet(
            this.bit.has(BitFlag::External),
            this.wide.external_path.take(),
        )?;

        return Ok(this);
    }
}

impl Cfg {
    /// Stops the build if `serde` is set for the enum and in `integral` too.
    /// Only one of them could win.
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

    /// Reads one setting. `false` if it is not known here.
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
                    return repr.fail("repr must be an integer type");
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

/// Reads the settings in `integral = […]`, and rejects those that make no sense
/// for flags.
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
    // A set of flags is not a number, so it has no `+` and no conversion to
    // `f32`. Shifts are allowed (ADR 0028).
    int.deny_flags(NOT_A_NUMBER, |flag| {
        let name = flag.name();
        return format!(
            "bitflag value types have no `{name}`; a set of flags is no number"
        );
    });
    // `-flags` makes no sense either. The opposite of a set is `!flags` (ADR
    // 0028).
    int.deny_flags(IntegralFlag::NEG, |flag| {
        let name = flag.name();
        return format!(
            "bitflag value types have no `{name}`; the complement of a set \
            of flags is `!`"
        );
    });
    // Of the methods of the primitive, only those about bits are useful.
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

/// What a set of flags doesn't have, because it is not a number.
const NOT_A_NUMBER: &[IntegralFlag] = &[
    IntegralFlag::MathAdd,
    IntegralFlag::MathSub,
    IntegralFlag::MathMul,
    IntegralFlag::MathDiv,
    IntegralFlag::MathRem,
    IntegralFlag::IntoFloat,
];

// =============================================================================

/// The names of generated items.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum BitflagName {
    /// `__FlagSeal`: the private trait of the enum's friends.
    SealTrait,
    /// `__FlagBit`: the trait of types that can be combined with a flag.
    BitTrait,
    /// `conv_perm` for an enum `Perm`: turns a friend into bits.
    Conversion,
    /// `__FlagToken`: used instead of the traits if they come from the facet
    /// crate (ADR 0038).
    Token,
    /// `PermValue` for an enum `Perm`: the value type. `value_name` can change
    /// it.
    Value,
    /// `PermItems`: a helper type that holds generated functions (ADR 0026).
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

/// Which flags are on.
pub(crate) type BitFlags = Flags<BitFlag>;

/// Everything that can be in `with = …` and `without = …`.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum BitFlag {
    /// `Hash` for the enum.
    Hash,
    /// `Debug` for the enum.
    Debug,
    /// Generates the value type. Without it, you write that type yourself.
    MakeValue,
    /// `Display` for both types.
    Display,
    /// Leaves out the `__` in front of generated names, so that the generated
    /// code is easier to read.
    HumanReadable,
    /// Uses the traits of the facet crate.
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

in_order!(<BitFlag as Flag>::ROWS, flag);
