//! The settings of an integer or float type: everything you write in
//! `#[typekin::integral(...)]`.
//!
//! They are read first. Then each part that depends on something else is
//! decided, such as what `checked` turns off. Settings that don't go together
//! stop the build.

use std::collections::BTreeSet;
use std::fmt::{
    Debug,
    Formatter,
};

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use quote::quote;
use syn::Path;
use syn::parse::{
    Parse,
    ParseStream,
};
#[cfg(test)]
use testable::testable;
use typekin_proof::v1::internal::hot::Round;

use crate::domain::float::MathProvider;
use crate::domain::int_form::{
    Form,
    Opaque,
};
use crate::domain::syntax::Domain;
use crate::machinery::flags::{
    Features,
    Flag as _,
    Flags,
    Group,
    parse_without,
};
use crate::machinery::forward::Table;
use crate::machinery::friend::{
    Capability,
    Declaration,
    FLOAT,
    Friend,
    INTEGRAL,
    any_friend_has,
    upsert_friend,
};
use crate::machinery::hide::{
    HideCfg,
    HideIn,
};
use crate::machinery::lib as zz;
use crate::machinery::lib::{
    Key,
    Konst,
    Konsts,
    NIGHTLY,
    Named,
    Site,
    ValidationCfg,
    assert_in_order,
};
use crate::machinery::runner::MkErr;
use crate::machinery::values::{
    N,
    Num,
    OPS,
    OpKind,
    OpSpec,
};
use crate::typ::float::maker::explicit_float_order;
use crate::typ::numeric::flags::{
    NumericFlag,
    NumericFlags,
};
use crate::typ::numeric::overlay::{
    Arithmetic,
    Overlay,
    OverlayKind,
    Overlays,
    RhsKind,
    Slot,
    Slots,
};
use crate::typ::numeric::produce::Produce;
use crate::typing::marker_tree;

/// Which macro was used, and so how values are compared.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Kind {
    /// `integral`, and the macros for a single overlay.
    #[default]
    Int,
    /// `ieee_float`: compares like `f64`. `-0.0` stays `-0.0`.
    IeeeFloat,
    /// `total_float`: compares with `total_cmp`, so NaN is equal to itself.
    TotalFloat,
    /// `normalized_float`: NaN is not valid, and `-0.0` is stored as `0.0`.
    NormalizedFloat,
}

/// The traits that compare two values of the type.
const COMPARISONS: [NumericFlag; 4] = [
    NumericFlag::PartialEq,
    NumericFlag::Eq,
    NumericFlag::PartialOrd,
    NumericFlag::Ord,
];

/// When the generated code may panic.
///
/// Under `checked` it never may. An operation that can fail then returns an
/// error: `Some(5)` if the result was not valid, and `None` if there was no
/// result, such as after an overflow. With the overlay `error` it is that enum.
/// Functions that would have to panic are left out.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum PanicAt {
    /// An invalid result and an overflow panic.
    #[default]
    Anything,
    /// Nothing panics. This is the `checked` overlay.
    Nothing,
}

impl PanicAt {
    /// Whether operations return an error instead of panicking.
    pub(crate) fn fallible(self) -> bool {
        return self == Self::Nothing;
    }
}

/// `round = half_away`, `floor` or `ceil`: how a `Rescale` friend is rounded if
/// the result is not a whole number.
impl Named for Round {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::HalfAway, "half_away"),
        (Self::Floor, "floor"),
        (Self::Ceil, "ceil"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

assert_in_order!(Round::TABLE, 0);

/// How the value is stored. Only the storage overlays choose it, such as
/// `niche_storage`. If there is none, typekin uses `Enum` for small domains if
/// the type may use `unsafe`, and `Plain` otherwise.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Storage {
    /// As the primitive, or as a `NonZero` if zero is not valid.
    Plain,
    /// As an enum with one variant for each number, so that the compiler knows
    /// which ones are valid. Only for small domains (`ENUM_STORAGE_MAX`).
    Enum,
    /// As the smallest primitive that can hold every valid value. A `u32` with
    /// `domain = 0..=100` is stored as a `u8`.
    Narrow,
    /// As a `NonZero`, although zero is valid. Some other number is not, so the
    /// stored numbers are changed until that one is 0 (ADR 0012).
    Niche,
    /// As a pattern type, which only a nightly compiler has. It needs `unsafe`
    /// (U6).
    Pattern,
}

impl Named for Storage {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Plain, "plain"),
        (Self::Enum, "enum"),
        (Self::Narrow, "narrow"),
        (Self::Niche, "niche"),
        (Self::Pattern, "pattern"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

assert_in_order!(Storage::TABLE, 0);

/// What an operator or method does if its calculation can fail.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Translation {
    /// Nothing: it can't fail, or it returns the error.
    Pass,
    /// It panics.
    Unwrap,
}

/// What to do if a calculation `fails`. Without `checked` it panics. Under
/// `checked` it returns a `Result`. If the return type can't change, as for
/// `+=` or `Step`, there is no way to report the error. Then this is `None`,
/// and the operator or method is left out.
pub(crate) fn translate(
    fails: bool,
    panic_at: PanicAt,
    fixed_output: bool,
) -> Option<Translation> {
    if !fails {
        return Some(Translation::Pass);
    }
    if !panic_at.fallible() {
        return Some(Translation::Unwrap);
    }
    return match fixed_output {
        true => None,
        false => Some(Translation::Pass),
    };
}

/// The parts that a bitflag has only once, for the enum and the value type
/// together. So `integral = […]` can't name them.
pub(crate) const ON_THE_ROOT: [NumericFlag; 2] = [
    NumericFlag::Konst,
    NumericFlag::Error,
];

/// The error for a part that `integral = […]` can't name.
pub(crate) fn on_the_root(part: NumericFlag) -> String {
    return format!(
        "`{}` belongs on the bitflag root, not in integral = [..]",
        part.name()
    );
}

/// The settings that hold for the whole type.
#[derive(Default)]
pub(crate) struct TypeWide {
    pub(crate) konst: Konst,
    /// When the generated code may panic. Only the `checked` overlay changes
    /// this.
    pub(crate) panic_at: PanicAt,
    /// Where you wrote the overlay `error`. Then everything that can fail
    /// returns a generated error type. Otherwise the error is the invalid
    /// value, or `()`.
    pub(crate) error: Option<Span>,
    /// The storage that an overlay asks for, and where you wrote it.
    pub(crate) storage: Option<(Storage, Span)>,
    /// Whether the type has the overlay `unsafe`. The build can overrule it
    /// (`generates_unsafe`).
    pub(crate) unsafe_requested: bool,
    /// `error_msg = …`: your own message for an invalid value.
    pub(crate) message: Option<String>,
    /// `round = ...`, and where you wrote it.
    pub(crate) round: Option<(Round, Span)>,
}

impl TypeWide {
    /// Reads one of these settings. `false` if it is another one.
    pub(crate) fn parse_attr(
        &mut self,
        attr: Key,
        rest: ParseStream,
    ) -> syn::Result<bool> {
        match attr {
            Key::ErrorMsg => self.message = Some(zz::parse_message(rest)?),
            Key::Round => self.round = Some(zz::parse_spanned_choice(rest)?),
            _ => return Ok(false),
        }

        return Ok(true);
    }

    /// Whether the generated code may use `unsafe` (ADR 0011).
    pub(crate) fn generates_unsafe(&self) -> bool {
        return zz::allows_unsafe(self.unsafe_requested);
    }

    /// Takes over the settings of the type that this one is a part of, such as
    /// a bitflag.
    pub(crate) fn embed(
        &mut self,
        outer: &Self,
    ) {
        self.konst = outer.konst;
        self.message = outer.message.clone();
        self.error = outer.error;
        self.unsafe_requested = outer.unsafe_requested;
    }
}

/// What is needed to decide which operators there are.
struct Level<'a> {
    flags: NumericFlags,
    arithmetic: Arithmetic,
    produce: &'a Produce,
}

impl Level<'_> {
    /// `operator` with `rhs` on the right, if the type has it. `+=` comes along
    /// with `+`, unless `+` returns something else than the type.
    fn slot(
        &self,
        operator: &OpSpec,
        rhs: RhsKind,
    ) -> Option<Slot> {
        if !self.flags.has(NumericFlag::of_op(operator.op)) {
            return None;
        }
        let assign = self.produce.is_self()
            && NumericFlag::of_assign(operator.op)
                .is_some_and(|it| self.flags.has(it));
        return Some(Slot {
            rhs,
            arithmetic: self.arithmetic,
            produce: self.produce.clone(),
            assign,
        });
    }
}

/// All settings of a type.
pub(crate) struct Cfg {
    pub(crate) wide: TypeWide,
    /// Whether to leave out `of` and `try_of`. Packed types do.
    pub(crate) without_of: bool,
    /// What the primitive can do as a friend, without being named as one.
    pub(crate) primitive: &'static [Capability],
    /// The features in `overlay`, and what the type can have of them.
    pub(crate) features: Features<NumericFlag>,
    /// The parts in `without`. They are not in `flags`.
    pub(crate) without: NumericFlags,
    /// The `Default` in your `#[derive]`. Typekin removes it there and writes
    /// the impl itself.
    pub(crate) derived_default: Option<Path>,
    pub(crate) tree: Option<marker_tree::Cfg>,
    pub(crate) validation: ValidationCfg,
    pub(crate) friends: BTreeSet<Friend>,
    /// Which parts are on.
    pub(crate) flags: NumericFlags,
    pub(crate) ty_out: Produce,
    pub(crate) overlay: Overlays<NumericFlag>,
    /// All operators, for each right-hand side.
    pub(crate) slots: Slots,
    /// Whether the check must be `const` in any case. Bitflags need that for
    /// their constants.
    pub(crate) const_validation_required: bool,
    /// Whether you wrote the struct yourself (`without = make_value` of a
    /// bitflag). Then typekin can't add a `derive` to it, and `lit!` can't make
    /// it.
    pub(crate) user_declared: bool,
    pub(crate) hide_in: HideIn,
    pub(crate) kind: Kind,
    /// `math = ...`: where functions such as `sin` come from. Only for floats.
    pub(crate) math: MathProvider,
    /// Whether the field of the struct is not private. Then other code can
    /// store an invalid value.
    pub(crate) visible_value: bool,
    math_span: Option<Span>,
    /// Set by packed types: what error messages say about an invalid value,
    /// instead of naming a generated function.
    pub(crate) verdict: Option<String>,
    /// Set by packed types: the domain to publish, instead of a generated
    /// function.
    pub(crate) domain_dsl: Option<String>,
    /// Set by bitflags: what a text must look like for `parse()`, if not a
    /// number.
    pub(crate) syntax: Option<String>,
    /// Set by packed types: why the domain has no ranges, instead of naming a
    /// generated function.
    pub(crate) opaque: Option<Opaque>,
    /// Set by packed types: the ranges to publish, although a generated
    /// function checks the value.
    pub(crate) source_form: Option<Form>,
}

impl Cfg {
    /// The settings before anything is read.
    fn new(
        kind: Kind,
        konst: Konst,
    ) -> Self {
        return Self {
            wide: TypeWide {
                konst,
                ..Default::default()
            },
            without_of: false,
            primitive: &[],
            features: Features::new(Flags::possible(kind != Kind::Int)),
            without: NumericFlags::of(&[]),
            derived_default: None,
            tree: None,
            validation: ValidationCfg::default(),
            friends: BTreeSet::new(),
            flags: NumericFlags::default(),
            ty_out: Produce::default(),
            overlay: Overlays::default(),
            slots: Slots::default(),
            const_validation_required: false,
            user_declared: false,
            hide_in: HideIn::default(),
            kind,
            math: MathProvider::default(),
            visible_value: false,
            math_span: None,
            verdict: None,
            domain_dsl: None,
            syntax: None,
            opaque: None,
            source_form: None,
        };
    }

    /// Whether the value is stored as a `NonZero`.
    pub(crate) fn requires_non_zero_storage(&self) -> bool {
        return self.flags.has(NumericFlag::NonZero)
            && self.validation.domain_excludes_zero();
    }

    /// Whether only typekin can store a value, so that every stored value is
    /// valid. That is so if the field is private, the type is in its hidden
    /// module (ADR 0013), and typekin wrote the struct. Everything that skips a
    /// check relies on this.
    pub(crate) fn owns_value(&self) -> bool {
        return !self.visible_value
            && !self.user_declared
            && self.hide_in != HideIn::Off;
    }

    /// What error messages say about an invalid value, such as `not in
    /// 0..=100`.
    fn verdict(&self) -> Option<String> {
        return self.verdict.clone().or_else(|| self.validation.verdict());
    }

    /// The error messages of the type.
    pub(crate) fn messages(
        &self,
        ty: &Ident,
        raw: Num,
    ) -> zz::Messages {
        let syntax = self
            .syntax
            .clone()
            .unwrap_or_else(|| zz::Messages::raw_syntax(raw));
        return zz::Messages::new(
            ty,
            self.verdict(),
            syntax,
            self.wide.message.clone(),
        );
    }

    /// Whether `BITS` is on the type itself, and not in the facet module.
    pub(crate) fn inherent_bits(&self) -> bool {
        return self.flags.has(NumericFlag::CoreBits)
            && !(self.facet_inline_bodies()
                && self.konst_for(&[Konsts::Facet]));
    }

    /// Whether the facet module has the methods of `table`, and the flag that
    /// turns them on. Methods that must be `const` are also on the type itself.
    pub(crate) fn facet_forwards(
        &self,
        table: Table,
    ) -> Option<NumericFlag> {
        // The facet module's `FloatMath` needs its `CoreFloat`. If that is off,
        // the methods stay on the type itself.
        if table == Table::FloatMath && !self.flags.has(NumericFlag::CoreFloat)
        {
            return None;
        }
        let flag = NumericFlag::of_table(table);
        return (self.facet_inline_bodies() && self.flags.has(flag))
            .then_some(flag);
    }

    /// Whether `try_into_u8` and so on are in the facet module. Its trait has
    /// all of them, so the type must have all of them too. Bitflags have none
    /// to floats.
    pub(crate) fn facet_conversions(&self) -> bool {
        return self.flags.has(NumericFlag::TryInto)
            && self.flags.has(NumericFlag::IntoFloat);
    }

    /// Whether `try_into_u8` and so on are on the type itself.
    pub(crate) fn inherent_try_into(&self) -> bool {
        return self.flags.has(NumericFlag::TryInto)
            && !(self.facet_conversions() && self.konst_for(&[Konsts::Facet]));
    }

    /// Whether `next` and its variants are in the facet module. Its trait has
    /// all three.
    pub(crate) fn facet_counter(&self) -> bool {
        return self.facet_inline_bodies()
            && self.flags.has(NumericFlag::Counter);
    }

    /// Whether the code of the methods is in the facet module. Not under
    /// `checked`, where they have other return types.
    fn facet_inline_bodies(&self) -> bool {
        return !self.wide.panic_at.fallible();
    }

    /// Whether `==` is derived. Only then can constants of the type be used in
    /// a `match`. A derive is not possible for generic types, for the overlay
    /// `pattern_storage`, for `total_float`, and if you wrote the struct
    /// yourself.
    pub(crate) fn structural_eq(
        &self,
        generic: bool,
    ) -> bool {
        return self.flags.has(NumericFlag::PartialEq)
            && self.kind != Kind::TotalFloat
            && !generic
            && !self.user_declared
            && self.storage_span(Storage::Pattern).is_none();
    }

    /// Whether `Copy` and `Clone` are derived. For a generic type, a derive
    /// would also require `T: Copy`. For `pattern_storage`, it crashes the
    /// compiler (rustc 1.102).
    pub(crate) fn derives_copy_clone(
        &self,
        generic: bool,
    ) -> bool {
        return !generic && self.storage_span(Storage::Pattern).is_none();
    }

    /// Whether `<` is derived. Not for `niche_storage`, because the stored
    /// numbers are in a different order than the values.
    fn structural_ord(
        &self,
        generic: bool,
    ) -> bool {
        return self.structural_eq(generic)
            && self.storage_span(Storage::Niche).is_none();
    }

    /// Whether the comparison `flag` is derived. If it is on but not derived,
    /// its impl must be written by hand. A float can't derive `Eq` and `Ord`.
    /// It derives `PartialOrd` only where that is as fast as a written one
    /// (`explicit_float_order`).
    pub(crate) fn derives(
        &self,
        generic: bool,
        flag: NumericFlag,
    ) -> bool {
        let float = self.kind != Kind::Int;
        let structural = match flag {
            NumericFlag::PartialEq => self.structural_eq(generic),
            NumericFlag::Eq => self.structural_eq(generic) && !float,
            NumericFlag::PartialOrd => self.structural_ord(generic),
            NumericFlag::Ord => self.structural_ord(generic) && !float,
            _ => unreachable!("only a comparison can be derived"),
        };
        return structural && self.flags.has(flag);
    }

    /// The `derive` of one comparison, without the `#[…]`.
    fn comparison_meta(
        &self,
        flag: NumericFlag,
    ) -> TokenStream {
        let (group, path) = match flag {
            NumericFlag::PartialEq => {
                (Konsts::PartialEq, quote! { ::core::cmp::PartialEq })
            }
            NumericFlag::Eq => (Konsts::Eq, quote! { ::core::cmp::Eq }),
            NumericFlag::PartialOrd => {
                (Konsts::PartialOrd, quote! { ::core::cmp::PartialOrd })
            }
            NumericFlag::Ord => (Konsts::Ord, quote! { ::core::cmp::Ord }),
            _ => unreachable!("only a comparison can be derived"),
        };
        let is_konst = self.konst_for(&[
            group,
            Konsts::Comparison,
        ]);
        return Konst::derive_meta(is_konst, path);
    }

    /// The `derive` of all comparisons that can be derived.
    pub(crate) fn derive_comparisons(
        &self,
        generic: bool,
    ) -> TokenStream {
        return COMPARISONS
            .iter()
            .filter(|it| self.derives(generic, **it))
            .map(|it| {
                let meta = self.comparison_meta(*it);
                if self.kind != Kind::Int && *it == NumericFlag::PartialOrd {
                    let targets = explicit_float_order();
                    return quote! { #[cfg_attr(not(#targets), #meta)] };
                }
                return quote! { #[#meta] };
            })
            .collect();
    }

    /// The comparisons of the enum that the value is stored as: those that the
    /// type derives, and what they need. The type itself may not have that, for
    /// example if you wrote its `PartialOrd` yourself. `PartialEq` and `Eq` are
    /// always there.
    pub(crate) fn storage_comparisons(&self) -> TokenStream {
        let ord = self.derives(false, NumericFlag::Ord);
        return COMPARISONS
            .iter()
            .filter(|it| match it {
                NumericFlag::PartialOrd => ord || self.derives(false, **it),
                NumericFlag::Ord => ord,
                _ => true,
            })
            .map(|it| {
                let meta = self.comparison_meta(*it);
                return quote! { #[#meta] };
            })
            .collect();
    }

    /// Decides which operators there are, once all friends are known. A generic
    /// type is its own friend here, because two impls would conflict otherwise.
    pub(crate) fn settle_slots(
        &mut self,
        generic: bool,
    ) {
        let level = Level {
            flags: self.flags,
            arithmetic: self.overlay.arithmetic(),
            produce: &self.ty_out,
        };
        let operands = |flag, capability| {
            let same = !generic && self.flags.has(flag);
            let friends = any_friend_has(&self.friends, capability);
            return [
                same.then_some(RhsKind::Same),
                friends.then_some(RhsKind::Friend(capability)),
            ];
        };
        let math = operands(NumericFlag::SelfMath, Capability::Math);
        let bit = operands(NumericFlag::SelfBit, Capability::Bit);
        for operator in OPS {
            let rhs = match operator.kind {
                OpKind::Arith => math,
                OpKind::Bitwise => bit,
                OpKind::Shift => [
                    None,
                    Some(RhsKind::ShiftAmount),
                ],
                OpKind::Unary => [
                    None,
                    Some(RhsKind::Unary),
                ],
            };
            let row = rhs
                .into_iter()
                .flatten()
                .filter_map(|rhs| level.slot(operator, rhs))
                .collect();
            self.slots.set(operator.op, row);
        }
    }

    /// Turns off `parts` because the type can't have them. If you asked for a
    /// feature of which nothing is left, that is an error, and `why` says why.
    pub(crate) fn deny(
        &mut self,
        parts: NumericFlags,
        why: impl Fn(&str) -> String,
    ) {
        self.features.deny(&mut self.flags, parts, why);
    }

    /// Stops the build for settings that need an integer or a float, if the
    /// type is the other one.
    fn check_kind_settings(&self) -> syn::Result<()> {
        let float = self.kind != Kind::Int;
        if !float && let Some(span) = self.math_span {
            return span.fail(
                "math selects the float math provider; integer domain \
                functions are always available",
            );
        }
        for overlay in self.overlay.iter() {
            overlay.check_numbers(float)?;
        }
        return Ok(());
    }

    /// Reads the domain, once the primitive is known: `..10` includes negative
    /// numbers for an `i8`, but not for a `u8`.
    pub(crate) fn resolve_domain(
        &mut self,
        raw: Num,
    ) -> syn::Result<()> {
        return self.validation.resolve(raw, self.math);
    }

    /// Decides everything that depends on the primitive and the domain.
    pub(crate) fn settle(
        &mut self,
        raw: Num,
    ) -> syn::Result<()> {
        assert!(
            self.validation.resolved_for() == Some(raw),
            "typekin resolve-before-settle invariant violated"
        );
        self.ty_out.check_raw(raw)?;
        self.settle_neg(raw);
        self.settle_bit_access(raw);
        self.settle_ascii(raw);
        self.settle_float_zeros()?;
        self.features.check()?;
        self.settle_default()?;
        let rejects =
            self.validation.has_validation() || self.wide.panic_at.fallible();
        zz::reject_needless_error(
            self.wide.error,
            rejects,
            "a `domain` or the `checked` overlay",
        )?;
        return Ok(());
    }

    /// Checks `Default`. With `#[derive(Default)]`, zero must be valid for
    /// sure, so the domain can't call your own functions. `default_or_panic` is
    /// for exactly that case: it checks zero when the program runs.
    fn settle_default(&self) -> syn::Result<()> {
        let zero = match self.kind {
            Kind::Int => "0",
            Kind::IeeeFloat | Kind::TotalFloat | Kind::NormalizedFloat => "0.0",
        };
        let admitted = self.validation.domain_admits_zero();
        let callbacks = !self.validation.callbacks.is_empty();
        if self.flags.has(NumericFlag::DefaultOrPanic) {
            if let Some(derive) = &self.derived_default {
                return derive.fail(
                    "`default_or_panic` generates `Default`; remove \
                    `#[derive(Default)]`",
                );
            }
            let why = match (admitted, callbacks) {
                (true, true) => return Ok(()),
                (false, _) => format!(
                    "`default_or_panic` would always panic: the domain does \
                    not admit {zero}"
                ),
                (true, false) => format!(
                    "`default_or_panic` is for functions in the domain; it \
                    admits {zero}, so use `#[derive(Default)]`"
                ),
            };
            return self.features.fail_at(NumericFlag::DefaultOrPanic, why);
        }
        let Some(derive) = &self.derived_default
        else {
            return Ok(());
        };
        if !admitted {
            return derive.fail(format!(
                "`Default` builds {zero}, which the domain does not admit; \
                admit {zero} or remove `Default`"
            ));
        }
        if callbacks {
            return derive.fail(format!(
                "`Default` cannot be derived with a function in the \
                domain; use `overlay = default_or_panic` for a `Default` that \
                panics when validation rejects {zero}, or implement \
                `Default` by hand"
            ));
        }
        return Ok(());
    }

    /// Turns off `-x` for unsigned integers.
    fn settle_neg(
        &mut self,
        raw: Num,
    ) {
        if matches!(raw, Num::Int(it) if !it.is_signed()) {
            self.flags.set(NumericFlag::MathNeg, false);
        }
    }

    /// Turns off `byte0` and so on for signed integers.
    fn settle_bit_access(
        &mut self,
        raw: Num,
    ) {
        if !matches!(raw, Num::Int(it) if it.is_signed()) {
            return;
        }
        self.deny(Flags::of(&[NumericFlag::BitAccess]), |name| {
            let raw = raw.name();
            return format!(
                "{name} splits an unsigned value into parts; {raw} is signed"
            );
        });
    }

    /// Turns off the ASCII methods for everything but `u8`.
    fn settle_ascii(
        &mut self,
        raw: Num,
    ) {
        if raw == Num::Int(N::U008) {
            return;
        }
        self.deny(Flags::of(&[NumericFlag::CoreAscii]), |name| {
            return format!("{name} requires a u8 type");
        });
    }

    /// Decides everything that doesn't depend on the primitive.
    ///
    /// `without` comes last: it removes parts from what the overlays and the
    /// kind of type decided. What follows, such as `settle`, never turns a part
    /// on again.
    pub(crate) fn resolve(&mut self) -> syn::Result<()> {
        if self.overlay.iter().any(Overlay::checks) {
            self.wide.panic_at = PanicAt::Nothing;
        }
        self.wide.storage = self.overlay.storage();
        self.wide.unsafe_requested =
            self.overlay.span_of(OverlayKind::Unsafe).is_some();
        if self.kind == Kind::NormalizedFloat {
            let domain = self.validation.domain.take();
            self.validation.domain =
                Some(Domain::without_nan(domain, Span::call_site()));
            self.validation.positive_zero = true;
        }
        self.check_kind_settings()?;
        self.resolve_layers();
        self.settle_flags()?;
        self.features.check()?;
        self.flags.remove(self.without);
        return Ok(());
    }

    /// Sets the parts, step by step: the defaults, then each overlay. The last
    /// one wins.
    fn resolve_layers(&mut self) {
        let all: &'static [Capability] = match self.kind {
            Kind::Int => &[
                Capability::Math,
                Capability::Bit,
                Capability::Rel,
            ],
            Kind::IeeeFloat | Kind::NormalizedFloat => &[
                Capability::Math,
                Capability::Rel,
            ],
            // `0.0` and `-0.0` are different values of the type, but the same
            // `f64`. If both were equal to the same `f64`, `==` would make no
            // sense.
            Kind::TotalFloat => &[Capability::Math],
        };
        self.primitive = all;
        for overlay in self.overlay.iter() {
            overlay.apply(
                &mut self.flags,
                &mut self.features,
                &mut self.primitive,
                all,
            );
        }
        // A role such as `int` also names parts that only integers have.
        self.flags.keep(Flags::possible(self.kind != Kind::Int));
    }

    /// Turns off what doesn't go together, such as sorting for numbers that
    /// start again at the beginning.
    fn settle_flags(&mut self) -> syn::Result<()> {
        if self.kind != Kind::Int {
            self.apply_float_totality();
            if self.kind == Kind::TotalFloat {
                self.deny(Flags::of(&[NumericFlag::PrimitiveLeft]), |name| {
                    return format!(
                        "{name} requires primitive equality, which \
                        total_float does not use"
                    );
                });
            }
        }

        if self.overlay.is_circular() {
            if self.flags.has(NumericFlag::Counter) {
                let span = self.overlay.conflict_span(&[OverlayKind::Counter]);
                return span.fail(
                    "the counter API steps through a linear order, which \
                    circular overlays lack; remove `counter` or the circular \
                    overlay",
                );
            }
            self.deny(Flags::group(Group::Ordering), |_| {
                return "circular overlays do not support linear ordering"
                    .to_string();
            });
            // There is no nearest value without an order.
            self.flags.remove(Flags::group(Group::Clamped));
        }

        self.settle_math()?;
        self.settle_step()?;

        if self.wide.panic_at.fallible() {
            self.settle_panic_at();
        }

        return Ok(());
    }

    /// Decides whether there is `float_math`. Without `math` there is none.
    /// `math = core` needs a nightly compiler.
    fn settle_math(&mut self) -> syn::Result<()> {
        if self.kind == Kind::Int {
            return Ok(());
        }
        if self.math == MathProvider::Core
            && !NIGHTLY
            && let Some(span) = self.math_span
        {
            return span.fail(
                "`math = core` reads the nightly `::core::fNN::math`; enable \
                typekin's `nightly` feature, or use `math = std`",
            );
        }
        if self.math == MathProvider::None {
            self.flags.set(NumericFlag::FloatMath, false);
        }
        return Ok(());
    }

    /// Checks the `step` overlay, and turns on `Step`. It needs a nightly
    /// compiler and a domain without your own functions. It can't be used with
    /// `checked`, because a step can't return an error.
    fn settle_step(&mut self) -> syn::Result<()> {
        let Some(span) = self.overlay.span_of(OverlayKind::Step)
        else {
            return Ok(());
        };
        if !NIGHTLY {
            return span.fail(
                "the `step` overlay implements the nightly `Step`; enable \
                typekin's `nightly` feature",
            );
        }
        if self.overlay.is_circular() {
            let conflict = self.overlay.conflict_span(&[OverlayKind::Step]);
            return conflict.fail(
                "the `step` overlay needs linear values; circular overlays \
                wrap around",
            );
        }
        if let Some(callback) = self.validation.callbacks.first() {
            return callback.path.fail(
                "the `step` overlay steps through the domain, which a \
                function leaves unknown",
            );
        }
        let arithmetic = self.overlay.arithmetic();
        let fails = match arithmetic {
            Arithmetic::Checked | Arithmetic::Primitive => true,
            Arithmetic::Saturating => false,
            Arithmetic::PrimitiveWrapping => self.validation.has_validation(),
        };
        if fails && self.wide.panic_at.fallible() {
            let conflict = self.overlay.conflict_span(&[
                OverlayKind::Step,
                OverlayKind::Checked,
            ]);
            return conflict.fail(
                "the `step` overlay cannot report failure; the `checked` \
                overlay reports a step past the domain or the type, which \
                `Step::forward` cannot return",
            );
        }
        self.flags.set(NumericFlag::Range, true);
        return Ok(());
    }

    /// Turns off what `checked` rules out: `+=`, `float_math` and
    /// `default_or_panic` would have to panic. There are also no proofs, because
    /// every result is checked.
    fn settle_panic_at(&mut self) {
        self.flags.set(NumericFlag::FloatMath, false);
        self.flags.set(NumericFlag::Proven, false);
        self.flags.remove(Flags::group(Group::AssignOps));
        self.deny(Flags::of(&[NumericFlag::MaxProofBudget]), |_| {
            return "the `checked` overlay validates every result and takes no \
                closure proofs"
                .to_string();
        });
        self.deny(Flags::of(&[NumericFlag::DefaultOrPanic]), |name| {
            return format!(
                "{name} panics when validation rejects the default, which the \
                `checked` overlay rules out"
            );
        });
    }

    /// Whether something is `const`, by the part `konst`.
    pub(crate) fn konst_for(
        &self,
        flags: &[Konsts],
    ) -> bool {
        return self.wide.konst.enables(flags);
    }

    /// Whether `try_make` is `const`. Without a domain it always is.
    pub(crate) fn try_make_konst(&self) -> bool {
        return !self.validation.has_validation()
            || self.konst_for(&[Konsts::TryMake]);
    }

    /// Whether the private functions `or_panic` and `or_err` are `const`: if
    /// anything that calls them is.
    pub(crate) fn helper_konst(&self) -> bool {
        return !self.validation.has_validation()
            || self.const_validation_required
            || (self.flags.has(NumericFlag::Counter)
                && self.konst_for(&[Konsts::Value]))
            || (self.flags.has(NumericFlag::Range)
                && self.konst_for(&[Konsts::Iterator]))
            || (!self.without_of && self.konst_for(&[Konsts::Friendship]))
            || OPS.iter().any(|op| {
                self.konst_for(&op.konsts())
                    && self
                        .slots
                        .of(op.op)
                        .iter()
                        .any(|it| it.produce.is_self())
            });
    }

    /// Reads `friend = ...` or `mapped = ...`.
    fn parse_friends(
        &mut self,
        declaration: Declaration,
        input: ParseStream,
    ) -> syn::Result<()> {
        let policy = match self.kind {
            Kind::Int => INTEGRAL,
            Kind::IeeeFloat | Kind::TotalFloat | Kind::NormalizedFloat => FLOAT,
        };
        return policy.parse_into(&mut self.friends, declaration, input);
    }

    /// Adds a friend whose value is read by the function `conv`.
    pub(crate) fn add_friend(
        &mut self,
        ty: &Ident,
        capabilities: impl IntoIterator<Item = Ident>,
        conv: Path,
    ) {
        upsert_friend(&mut self.friends, Friend::from(ty), |friend| {
            friend.capabilities.extend(capabilities);
            friend.conv = Some(conv);
            friend.returns = None;
        });
    }

    /// Reads all settings.
    fn parse_attrs(
        &mut self,
        input: ParseStream,
        site: Site,
    ) -> syn::Result<()> {
        return zz::parse_inner(input, site, |attr, rest| {
            if self.validation.parse_attr(attr, rest)?
                || self.wide.parse_attr(attr, rest)?
            {
                return Ok(true);
            }

            match attr {
                Key::Without => {
                    let span = rest.span();
                    self.without = parse_without(rest)?;
                    let misplaced = ON_THE_ROOT
                        .into_iter()
                        .find(|it| self.without.has(*it))
                        .filter(|_| site == Site::Nested);
                    if let Some(part) = misplaced {
                        return span.fail(on_the_root(part));
                    }
                }
                Key::Friend => {
                    self.parse_friends(Declaration::Friend, rest)?;
                }
                Key::Mapped => {
                    self.parse_friends(Declaration::Mapped, rest)?;
                }
                Key::Math => {
                    self.math_span = Some(rest.span());
                    self.math = rest.parse()?;
                }
                Key::Tree => {
                    self.tree = Some(marker_tree::Cfg::parse_attribute(rest)?);
                }
                Key::Produce => self.ty_out = rest.parse()?,
                Key::Overlay => {
                    let written = rest.parse()?;
                    match site {
                        Site::FixedOverlay => {
                            self.overlay.extend_fixed(written)?;
                        }
                        _ => self.overlay = written,
                    }
                }
                _ => return Ok(false),
            };

            return Ok(true);
        });
    }

    /// For `#[typekin::sequential]` and so on, in tests.
    #[cfg(test)]
    #[testable]
    fn parse_with_overlay(
        input: ParseStream,
        overlay: OverlayKind,
    ) -> syn::Result<Self> {
        return Self::parse_kind_with_overlay(input, overlay, Kind::Int);
    }

    /// Reads the settings of `#[typekin::integral]` or a float macro.
    pub(crate) fn parse_root(
        input: ParseStream,
        kind: Kind,
    ) -> syn::Result<Self> {
        return Self::parse_all(input, kind, Overlays::default(), Site::Root);
    }

    /// Reads the settings of a macro for a single overlay, such as
    /// `#[typekin::sequential]`.
    pub(crate) fn parse_kind_with_overlay(
        input: ParseStream,
        overlay: OverlayKind,
        kind: Kind,
    ) -> syn::Result<Self> {
        let overlay = Overlays::one(Overlay::fixed(overlay));
        return Self::parse_all(input, kind, overlay, Site::FixedOverlay);
    }

    fn parse_all(
        input: ParseStream,
        kind: Kind,
        overlay: Overlays<NumericFlag>,
        site: Site,
    ) -> syn::Result<Self> {
        let mut this = Self::new(kind, Konst::default());
        this.overlay = overlay;
        this.parse_attrs(input, site)?;
        this.wide.konst = Konst::of(!this.without.has(NumericFlag::Konst));
        this.resolve()?;
        this.wide.error =
            this.features.span_if_on(NumericFlag::Error, this.flags);
        return Ok(this);
    }

    /// Reads the settings of a type that is a part of another one. That one
    /// decides the rest.
    pub(crate) fn parse_with_konst_unresolved(
        input: ParseStream
    ) -> syn::Result<Self> {
        let mut this = Self::without_konst();
        this.parse_attrs(input, Site::Nested)?;
        return Ok(this);
    }

    /// The settings of such a type before anything is read. Nothing is `const`
    /// until the outer type says so.
    pub(crate) fn without_konst() -> Self {
        return Self::new(Kind::Int, Konst::None);
    }
}

impl Debug for Cfg {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return f.debug_struct("NumericCfg").finish_non_exhaustive();
    }
}

impl HideCfg for Cfg {
    fn hide_in(&self) -> &HideIn {
        return &self.hide_in;
    }
}

impl Parse for Cfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        return Self::parse_root(input, Kind::Int);
    }
}
