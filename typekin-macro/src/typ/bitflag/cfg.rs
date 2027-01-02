//! The settings of `#[typekin::bitflag]`.
//!
//! A bitflag has two types: the enum with the flags, and the value type, which
//! is a set of flags. The value type is an ordinary integer type. Its settings
//! are in `integral = […]`, and `numeric::cfg` reads them. Only a few of them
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

use crate::machinery::carrier::items_name;
use crate::machinery::flags::{
    Flag,
    Flags,
    Group,
    Part,
    parse_without,
};
use crate::machinery::friend::{
    BITFLAG_ROOT,
    Declaration,
    Friend,
};
use crate::machinery::hide::{
    HideCfg,
    HideIn,
};
use crate::machinery::lib as zz;
use crate::machinery::lib::{
    Key,
    Konst,
    Named,
    assert_in_order,
};
use crate::machinery::names::NameKey;
use crate::machinery::runner::{
    MkErr,
    MySpanned,
};
use crate::machinery::values::N;
use crate::typ::bitflag::methods::SerdeRepr;
use crate::typ::numeric;
use crate::typ::numeric::cfg::{
    ON_THE_ROOT,
    Storage,
    TypeWide,
    on_the_root,
};
use crate::typ::numeric::flags::NumericFlag;
use crate::typ::numeric::overlay::{
    OverlayKind,
    Resolved,
};
use crate::typing::marker_tree;

/// All settings of a bitflag.
pub(crate) struct Cfg {
    /// Types whose bits can be combined with a flag, as in `flag | friend`.
    pub(crate) friends: BTreeSet<Friend>,
    /// Which parts are on.
    pub(crate) bit: Flags<BitFlag>,
    /// How Serde writes the flags. `None` without `serde = …`.
    pub(crate) serde: Option<SerdeRepr>,
    /// The settings of the value type.
    pub(crate) int: Box<numeric::cfg::Cfg>,
    /// `tree = …`: marker types that are generated too.
    pub(crate) tree: Option<marker_tree::Cfg>,
    /// `repr = …`: the integer that holds the bits.
    pub(crate) repr: Option<N>,
    /// Settings that are written once but count for both types, such as
    /// `error_msg`.
    pub(crate) wide: TypeWide,
    /// `value_name = …`: the name of the value type.
    pub(crate) value_name: Option<Ident>,
    /// The generated code goes into a private module of its own. This is always
    /// on. Only typekin's own tests can turn it off.
    pub(crate) hide_in: HideIn,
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

    fn chosen(&self) -> Vec<&Ident> {
        return self.value_name.iter().collect();
    }
}

impl Parse for Cfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut this = Self {
            friends: Default::default(),
            bit: Flags::default(),
            serde: None,
            int: Box::new(numeric::cfg::Cfg::without_konst()),
            tree: None,
            repr: None,
            wide: TypeWide::default(),
            value_name: None,
            hide_in: Default::default(),
        };

        let mut nested = false;
        let mut without = Flags::of(&[]);
        zz::parse_inner(input, zz::Site::Root, |attr, rest| {
            if attr == Key::Without {
                without = parse_without(rest)?;
                return Ok(true);
            }
            nested |= attr == Key::Integral;
            return this.parse_attr(attr, rest);
        })?;
        this.bit.remove(without);
        this.wide.konst = Konst::of(this.bit.has(BitFlag::Konst));
        if !this.bit.has(BitFlag::Error) {
            this.wide.error = None;
        }
        // Without `integral = […]`, this is the same as an empty one.
        if !nested {
            *this.int = parse_integral.parse2(TokenStream::new())?;
        }

        this.reject_nested_serde()?;

        this.int.wide.embed(&this.wide);
        // Each flag becomes a constant of the value type. So the validation
        // must work in constants, even with `without = konst`.
        this.int.const_validation_required = true;
        // The code of both types is in the same module.
        this.int.hide_in = this.hide_in.clone();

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
        return match self.int.features.span_of(NumericFlag::Serialize) {
            Some(span) => span.fail(
                "the bitflag root's `serde = ...` already serializes the \
                value type; remove `serde` from integral = [..]",
            ),
            None => Ok(()),
        };
    }

    /// Reads one setting. `false` if it is not known here.
    fn parse_attr(
        &mut self,
        attr: Key,
        rest: ParseStream,
    ) -> syn::Result<bool> {
        match attr {
            Key::ErrorMsg => {
                return self.wide.parse_attr(attr, rest);
            }
            Key::Repr => {
                let repr: Ident = rest.parse()?;
                self.repr = N::of(&repr.to_string());
                if self.repr.is_none() {
                    return repr.fail("repr must be an integer type");
                }
            }
            Key::Overlay => {
                let overlay = rest.parse::<Resolved<BitFlag>>()?;
                self.wide.unsafe_requested = overlay.unsafe_requested;
                self.wide.error = overlay.features.span_of(BitFlag::Error);
                self.bit = overlay.flags;
            }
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
fn parse_integral(content: ParseStream) -> syn::Result<numeric::cfg::Cfg> {
    let mut int = numeric::cfg::Cfg::parse_with_konst_unresolved(content)?;
    if !int.ty_out.is_self() {
        return int
            .ty_out
            .my_span()
            .fail("bitflag integral configuration does not support produce");
    }
    if let Some(span) = int.overlay.span_of(OverlayKind::Unsafe) {
        return span.fail(
            "`unsafe` belongs on the bitflag root, not in integral = [..]",
        );
    }
    if let Some(overlay) = int.overlay.beyond_storage() {
        return overlay.span().fail(
            "bitflag integral configuration only supports storage overlays \
            and features",
        );
    }
    int.resolve()?;
    for part in ON_THE_ROOT {
        if let Some(span) = int.features.span_of(part) {
            return span.fail(on_the_root(part));
        }
    }
    match int.wide.storage {
        Some((Storage::Narrow, span)) => {
            return span.fail(
                "bitflag value types keep the enum's representation; remove \
                `narrow_storage`",
            );
        }
        Some((Storage::Pattern, span)) => {
            return span.fail(
                "bitflag value types derive `Clone` and `PartialEq`, which a \
                pattern-type field does not support; remove `pattern_storage`",
            );
        }
        _ => {}
    }
    // `-flags` makes no sense. The opposite of a set is `!flags`.
    int.flags.remove(Flags::of(NOT_A_NUMBER));
    for parts in [
        Flags::group(Group::CoreOverflow),
        Flags::of(&[NumericFlag::CoreAscii]),
    ] {
        int.deny(parts, |name| {
            return format!(
                "bitflag value types have no `{name}`; a set of flags keeps \
                only `core_bits`"
            );
        });
    }
    int.features.check()?;
    return Ok(int);
}

/// What a set of flags doesn't have, because it is not a number (ADR 0028).
/// Shifts are allowed, and of the methods of the primitive, those about bits.
const NOT_A_NUMBER: &[NumericFlag] = &[
    NumericFlag::MathAdd,
    NumericFlag::MathSub,
    NumericFlag::MathMul,
    NumericFlag::MathDiv,
    NumericFlag::MathRem,
    NumericFlag::MathNeg,
    NumericFlag::IntoFloat,
    NumericFlag::FmtExpLower,
    NumericFlag::FmtExpUpper,
    NumericFlag::CoreBytes,
    NumericFlag::CoreMath,
];

// =============================================================================

/// The names of generated items.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum BitflagName {
    /// `__FlagToken`: an empty type that shows which enum a friend of the facet
    /// module's traits belongs to (ADR 0038).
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
            Self::Token => "__FlagToken".to_string(),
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
            Self::Token | Self::Items => Span::call_site(),
        };
    }
}

/// A part of the enum, or of both types.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum BitFlag {
    /// `Hash` for the enum.
    Hash,
    /// `Debug` for the enum.
    Debug,
    /// Whether the generated code of both types can run in constants (ADR
    /// 0010).
    Konst,
    /// Generates the value type. Without it, you write that type yourself.
    MakeValue,
    /// `Display` for both types.
    Display,
    /// Generates the types of the errors of the value type.
    Error,
}

impl Flag for BitFlag {
    const PARTS: &'static [Part<Self>] = &[
        Part::on(Self::Hash, "hash"),
        Part::on(Self::Debug, "debug"),
        Part::on(Self::Konst, "konst"),
        Part::removable(Self::MakeValue, "make_value"),
        Part::off(Self::Display, "display"),
        Part::off(Self::Error, "error"),
    ];

    fn index(self) -> u32 {
        return self as u32;
    }
}

assert_in_order!(<BitFlag as Flag>::PARTS, flag);
