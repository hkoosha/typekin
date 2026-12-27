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
use std::sync::LazyLock;

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use syn::Path;
use syn::parse::{
    Parse,
    ParseStream,
};
use typekin_proof::internal::hot::Round;

use crate::domain::float::MathProvider;
use crate::domain::syntax::Domain;
use crate::domain::within::{
    Form,
    Opaque,
};
use crate::typ::float::maker::explicit_float_order;
use crate::typ::integral::flags::{
    IntegralFlag,
    IntegralFlags,
};
use crate::typ::integral::overlay::{
    Arithmetic,
    Overlay,
    OverlayKind,
    Overlays,
    RhsKind,
    Slot,
    Slots,
};
use crate::typ::integral::produce::Produce;
use crate::typ::integral::proof::ProveItem;
use crate::typing::marker_tree;
use crate::zmachinery::facet::base::Facet;
use crate::zmachinery::flags::{
    Flag,
    FlagSettings,
    needs,
};
use crate::zmachinery::forward::Table;
use crate::zmachinery::friend::{
    Capability,
    Declaration,
    FLOAT,
    Friend,
    INTEGRAL,
    any_friend_has,
    upsert_friend,
};
use crate::zmachinery::hide::{
    HideCfg,
    HideIn,
    Written,
};
use crate::zmachinery::lib as zz;
use crate::zmachinery::lib::{
    Key,
    Konst,
    Konsts,
    Named,
    Site,
    ValidationCfg,
    derive_attr,
    in_order,
};
use crate::zmachinery::lit::LitCfg;
use crate::zmachinery::quote::quote;
use crate::zmachinery::runner::MkErr;
use crate::zmachinery::values::{
    N,
    Num,
    OPS,
    OpKind,
    OpSpec,
};

/// Whether the value is stored as a `NonZero`, so that an `Option` of it needs
/// no extra space.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum NonZeroPolicy {
    /// Yes, if zero is not valid.
    #[default]
    Infer,
    /// Always. Packed types use this.
    Require,
    /// Never: `without = non_zero`.
    Suppress,
}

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
const COMPARISONS: [IntegralFlag; 4] = [
    IntegralFlag::PartialEq,
    IntegralFlag::Eq,
    IntegralFlag::PartialOrd,
    IntegralFlag::Ord,
];

/// When the generated code may panic.
///
/// Under `checked` it never may. An operation that can fail then returns an
/// error: `Some(5)` if the result was not valid, and `None` if there was no
/// result, such as after an overflow. With `error = Name` it is that enum.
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

/// `unsafe_code = allow` or `deny`: whether the generated code may use `unsafe`
/// where that makes it faster (ADR 0011).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum UnsafeCode {
    Allow,
    Deny,
}

impl Named for UnsafeCode {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Allow, "allow"),
        (Self::Deny, "deny"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

in_order!(UnsafeCode::TABLE, 0);

impl UnsafeCode {
    /// Whether the variable `TYPEKIN_NO_UNSAFE` is on. That wins even over an
    /// explicit `allow`. rustc records that it read the variable, so Cargo
    /// notices when it changes.
    pub(crate) const DISABLED: bool =
        Self::is_disabled_by(option_env!("TYPEKIN_NO_UNSAFE"));

    /// Whether this value of `TYPEKIN_NO_UNSAFE` turns `unsafe` off. An unknown
    /// value stops the build of this crate.
    pub(crate) const fn is_disabled_by(value: Option<&str>) -> bool {
        let Some(value) = value
        else {
            return false;
        };
        return match value.as_bytes() {
            b"1" | b"true" | b"TRUE" | b"True" => true,
            b"0" | b"false" | b"FALSE" | b"False" => false,
            _ => panic!(
                "TYPEKIN_NO_UNSAFE must be unset or one of: \
                0, 1, true, false, TRUE, FALSE, True, False"
            ),
        };
    }

    /// The setting to use: what you wrote, or else what the lints of your crate
    /// say about `unsafe_code`.
    fn resolve(written: Option<Self>) -> Self {
        if Self::DISABLED {
            return Self::Deny;
        }
        if let Some(policy) = written {
            return policy;
        }

        // The compiler starts once per crate, so this never changes.
        static DEFAULT: LazyLock<UnsafeCode> =
            LazyLock::new(|| UnsafeCode::from_args(&rustc_args()));
        return *DEFAULT;
    }

    /// Reads the lint level of `unsafe_code` from the arguments of the
    /// compiler. Cargo turns `[lints]` in your `Cargo.toml` into arguments such
    /// as `--forbid=unsafe_code`. If there are several, the last one counts.
    fn from_args(args: &[String]) -> Self {
        const LEVELS: [(&str, &str, UnsafeCode); 5] = [
            ("-A", "--allow", UnsafeCode::Allow),
            ("-W", "--warn", UnsafeCode::Deny),
            ("", "--force-warn", UnsafeCode::Deny),
            ("-D", "--deny", UnsafeCode::Deny),
            ("-F", "--forbid", UnsafeCode::Deny),
        ];
        let lint = Key::UnsafeCode.name();
        let mut found = Self::Allow;
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            for (short, long, policy) in LEVELS {
                let name = if arg == long || (!short.is_empty() && arg == short)
                {
                    args.next().map(String::as_str)
                }
                else {
                    arg.strip_prefix(long)
                        .and_then(|it| it.strip_prefix('='))
                        .or_else(|| {
                            arg.strip_prefix(short)
                                .filter(|_| !short.is_empty())
                        })
                };
                let Some(name) = name
                else {
                    continue;
                };
                // `unsafe-code` is the same lint.
                if name
                    .bytes()
                    .map(|it| if it == b'-' { b'_' } else { it })
                    .eq(lint.bytes())
                {
                    found = policy;
                }
                break;
            }
        }
        return found;
    }
}

/// The arguments of the compiler, which this macro is a part of. If they are
/// too long, Cargo writes them to a file and passes `@path`.
fn rustc_args() -> Vec<String> {
    let mut args = Vec::new();
    for arg in std::env::args().skip(1) {
        let Some(path) = arg.strip_prefix('@')
        else {
            args.push(arg);
            continue;
        };
        let text = std::fs::read_to_string(path).unwrap_or_else(|error| {
            panic!("cannot read the rustc argument file {path}: {error}")
        });
        args.extend(text.lines().map(str::to_owned));
    }
    return args;
}

impl Default for UnsafeCode {
    fn default() -> Self {
        return Self::resolve(None);
    }
}

impl Parse for UnsafeCode {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        return Ok(Self::resolve(Some(zz::parse_choice(input)?)));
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

in_order!(Round::TABLE, 0);

/// `storage = ...`: how the value is stored. If you don't say, typekin chooses
/// `Enum` for small domains, and `Default` otherwise.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Storage {
    /// As the primitive, or as a `NonZero` if zero is not valid.
    Default,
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
        (Self::Default, "default"),
        (Self::Enum, "enum"),
        (Self::Narrow, "narrow"),
        (Self::Niche, "niche"),
        (Self::Pattern, "pattern"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

in_order!(Storage::TABLE, 0);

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

/// The settings that hold for the whole type.
#[derive(Default)]
pub(crate) struct TypeWide {
    pub(crate) konst: Konst,
    /// When the generated code may panic. Only the `checked` overlay changes
    /// this.
    pub(crate) panic_at: PanicAt,
    /// `error = ...`: the error type of everything that can fail.
    pub(crate) error: zz::ErrorChoice,
    /// `unsafe_code = ...`, or what the lints say.
    pub(crate) unsafe_code: UnsafeCode,
    /// `storage = ...`, and where you wrote it.
    pub(crate) storage: Option<(Storage, Span)>,
    /// `noun` and `message`, for error messages.
    pub(crate) wording: zz::Wording,
    /// `round = ...`, and where you wrote it.
    pub(crate) round: Option<(Round, Span)>,
    /// `external_path = ...`: where the facet crate is.
    pub(crate) external_path: Option<Path>,
}

impl TypeWide {
    /// Reads one of these settings. `false` if it is another one.
    pub(crate) fn parse_attr(
        &mut self,
        attr: Key,
        rest: ParseStream,
    ) -> syn::Result<bool> {
        match attr {
            Key::Konst => self.konst = rest.parse()?,
            Key::Error => self.error = zz::parse_error(rest)?,
            Key::Noun | Key::Message => {
                return self.wording.parse_attr(attr, rest);
            }
            Key::UnsafeCode => self.unsafe_code = rest.parse()?,
            Key::Storage => {
                self.storage = Some(zz::parse_spanned_choice(rest)?)
            }
            Key::Round => self.round = Some(zz::parse_spanned_choice(rest)?),
            Key::ExternalPath => self.external_path = Some(rest.parse()?),
            _ => return Ok(false),
        }

        return Ok(true);
    }

    /// Takes over the settings of the type that this one is a part of, such as
    /// a bitflag.
    pub(crate) fn embed(
        &mut self,
        outer: &Self,
    ) {
        self.konst = outer.konst;
        self.unsafe_code = outer.unsafe_code;
        self.wording = outer.wording.clone();
    }
}

/// What is needed to decide which operators there are.
struct Level<'a> {
    flags: IntegralFlags,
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
        if !self.flags.has(IntegralFlag::of_op(operator.op)) {
            return None;
        }
        let assign = operator.kind != OpKind::Unary
            && self.produce.is_self()
            && self.flags.has(IntegralFlag::Assign);
        return Some(Slot {
            rhs,
            arithmetic: self.arithmetic,
            produce: self.produce.clone(),
            assign,
        });
    }
}

/// All settings of a type.
#[derive(Default)]
pub(crate) struct Cfg {
    pub(crate) wide: TypeWide,
    /// Whether to leave out `of` and `try_of`. Packed types do.
    pub(crate) without_of: bool,
    /// What the primitive can do as a friend, without being named as one.
    pub(crate) primitive: &'static [Capability],
    /// The `with` and `without` of the type itself.
    root: FlagSettings<IntegralFlag>,
    /// The first flag that you turned on but that the type can't have, and why
    /// not. This becomes an error later.
    denied: Option<(Span, String)>,
    /// The `Default` in your `#[derive]`. Typekin removes it there and writes
    /// the impl itself.
    pub(crate) derived_default: Option<Path>,
    pub(crate) tree: Option<marker_tree::Cfg>,
    pub(crate) validation: ValidationCfg,
    pub(crate) friends: BTreeSet<Friend>,
    pub(crate) flags: IntegralFlags,
    pub(crate) non_zero: NonZeroPolicy,
    pub(crate) ty_out: Produce,
    pub(crate) overlay: Overlays,
    /// All operators, for each right-hand side.
    pub(crate) slots: Slots,
    /// Whether the check must be `const` in any case. Bitflags need that for
    /// their constants.
    pub(crate) const_validation_required: bool,
    /// Whether you wrote the struct yourself (`without = make_value` of a
    /// bitflag). Then typekin can't add a `derive` to it.
    pub(crate) user_declared: bool,
    pub(crate) hide_in: HideIn,
    /// The names that you used, as you wrote them.
    pub(crate) written: Written,
    /// `lit_name` and `lit_path`.
    pub(crate) lit: LitCfg,
    /// `prove = [...]`: operations whose result must always be valid.
    pub(crate) prove: Vec<ProveItem>,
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
    /// Where the facet crate is, if the type uses it (ADR 0038).
    pub(crate) facet: Option<Facet>,
}

impl Cfg {
    /// Whether the value is stored as a `NonZero`.
    pub(crate) fn requires_non_zero_storage(&self) -> bool {
        return match self.non_zero {
            NonZeroPolicy::Infer => self.validation.domain_excludes_zero(),
            NonZeroPolicy::Require => true,
            NonZeroPolicy::Suppress => false,
        };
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
    pub(crate) fn verdict(&self) -> Option<String> {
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
            &self.wide.wording,
        );
    }

    /// Uses the facet crate only if the type does that this one is a part of.
    pub(crate) fn embed_facet(
        &mut self,
        facet: bool,
        external_path: Option<Path>,
    ) -> syn::Result<()> {
        self.wide.external_path = external_path;
        self.flags.set(IntegralFlag::External, facet);
        return self.settle_facet();
    }

    /// Finds the facet crate.
    fn settle_facet(&mut self) -> syn::Result<()> {
        let enabled = self.flags.has(IntegralFlag::External);
        self.facet = Facet::of(enabled, self.wide.external_path.as_ref())?;
        return Ok(());
    }

    /// Whether the methods of the facet crate are `const`. That needs a nightly
    /// compiler. Without it, a `const` method must stay on the type itself.
    pub(crate) fn const_facet(&self) -> bool {
        return self.facet.is_some() && self.konst_for(&[Konsts::Facet]);
    }

    /// Whether `BITS` is on the type itself, and not in the facet crate.
    pub(crate) fn inherent_bits(&self) -> bool {
        return self.flags.has(IntegralFlag::CoreBits)
            && !(self.facet_inline_bodies()
                && self.konst_for(&[Konsts::Facet]));
    }

    /// Whether the facet crate has the methods of `table`, and the flag that
    /// turns them on. Methods that must be `const` are also on the type itself.
    pub(crate) fn facet_forwards(
        &self,
        table: Table,
    ) -> Option<IntegralFlag> {
        // The facet crate's `FloatMath` needs its `CoreFloat`. If that is off,
        // the methods stay on the type itself.
        if table == Table::FloatMath && !self.flags.has(IntegralFlag::CoreFloat)
        {
            return None;
        }
        let flag = IntegralFlag::of_table(table);
        return (self.facet_inline_bodies() && self.flags.has(flag))
            .then_some(flag);
    }

    /// Whether `try_into_u8` and so on are in the facet crate. Its trait has
    /// all of them, so the type must have all of them too. Bitflags have none
    /// to floats.
    pub(crate) fn facet_conversions(&self) -> bool {
        return self.facet.is_some()
            && self.flags.has(IntegralFlag::TryInto)
            && self.flags.has(IntegralFlag::IntoFloat);
    }

    /// Whether `try_into_u8` and so on are on the type itself.
    pub(crate) fn inherent_try_into(&self) -> bool {
        return self.flags.has(IntegralFlag::TryInto)
            && !(self.facet_conversions() && self.konst_for(&[Konsts::Facet]));
    }

    /// Whether `next` and its variants are in the facet crate. Its trait has
    /// all three.
    pub(crate) fn facet_counter(&self) -> bool {
        return self.facet_inline_bodies()
            && self.flags.has(IntegralFlag::FnNext)
            && self.flags.has(IntegralFlag::FnSaturatingNext)
            && self.flags.has(IntegralFlag::FnCheckedNext);
    }

    /// Whether the code of the methods is in the facet crate. Not under
    /// `checked`, where they have other return types.
    fn facet_inline_bodies(&self) -> bool {
        return self.facet.is_some() && !self.wide.panic_at.fallible();
    }

    /// Whether `==` is derived. Only then can constants of the type be used in
    /// a `match`. A derive is not possible for generic types, for `storage =
    /// pattern`, for `total_float`, and if you wrote the struct yourself.
    pub(crate) fn structural_eq(
        &self,
        generic: bool,
    ) -> bool {
        return self.flags.has(IntegralFlag::PartialEq)
            && self.kind != Kind::TotalFloat
            && !generic
            && !self.user_declared
            && self.storage_span(Storage::Pattern).is_none();
    }

    /// Whether `Copy` and `Clone` are derived. For a generic type, a derive
    /// would also require `T: Copy`. For `storage = pattern`, it crashes the
    /// compiler (rustc 1.102).
    pub(crate) fn derives_copy_clone(
        &self,
        generic: bool,
    ) -> bool {
        return !generic && self.storage_span(Storage::Pattern).is_none();
    }

    /// Whether `<` is derived. Not for `storage = niche`, because the stored
    /// numbers are in a different order than the values.
    pub(crate) fn structural_ord(
        &self,
        generic: bool,
    ) -> bool {
        return self.structural_eq(generic)
            && self.storage_span(Storage::Niche).is_none();
    }

    /// The `derive` of one comparison, or `None` if its impl must be written by
    /// hand. A float can't derive `Eq` and `Ord`. It derives `PartialOrd` only
    /// where that is as fast as a written one (`explicit_float_order`).
    pub(crate) fn derived_comparison(
        &self,
        generic: bool,
        flag: IntegralFlag,
    ) -> Option<TokenStream> {
        let float = self.kind != Kind::Int;
        let (structural, group, path) = match flag {
            IntegralFlag::PartialEq => (
                self.structural_eq(generic),
                Konsts::PartialEq,
                quote! { ::core::cmp::PartialEq },
            ),
            IntegralFlag::Eq => (
                self.structural_eq(generic) && !float,
                Konsts::Eq,
                quote! { ::core::cmp::Eq },
            ),
            IntegralFlag::PartialOrd => (
                self.structural_ord(generic),
                Konsts::PartialOrd,
                quote! { ::core::cmp::PartialOrd },
            ),
            IntegralFlag::Ord => (
                self.structural_ord(generic) && !float,
                Konsts::Ord,
                quote! { ::core::cmp::Ord },
            ),
            _ => unreachable!("`{}` is no comparison", flag.name()),
        };
        if !structural || !self.flags.has(flag) {
            return None;
        }
        let is_konst = self.konst_for(&[
            group,
            Konsts::Comparison,
        ]);
        let meta = Konst::derive_meta(is_konst, path);
        if float && flag == IntegralFlag::PartialOrd {
            let targets = explicit_float_order();
            return Some(quote! { #[cfg_attr(not(#targets), #meta)] });
        }
        return Some(quote! { #[#meta] });
    }

    /// The `derive` of all comparisons that can be derived.
    pub(crate) fn derive_comparisons(
        &self,
        generic: bool,
    ) -> TokenStream {
        return COMPARISONS
            .iter()
            .filter_map(|it| self.derived_comparison(generic, *it))
            .collect();
    }

    /// The comparisons of the enum that the value is stored as. `PartialEq` and
    /// `Eq` are always there, because the other traits of the type need them.
    pub(crate) fn storage_comparisons(&self) -> TokenStream {
        return COMPARISONS
            .iter()
            .filter_map(|it| {
                return self.derived_comparison(false, *it).or_else(|| {
                    return match it {
                        IntegralFlag::PartialEq => {
                            Some(derive_attr(quote! { ::core::cmp::PartialEq }))
                        }
                        IntegralFlag::Eq => {
                            Some(derive_attr(quote! { ::core::cmp::Eq }))
                        }
                        _ => None,
                    };
                });
            })
            .collect();
    }

    /// Decides which operators there are, once all friends are known. A generic
    /// type is its own friend here, because two impls would conflict otherwise.
    pub(crate) fn settle_slots(
        &mut self,
        generic: bool,
    ) -> syn::Result<()> {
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
        let math = operands(IntegralFlag::SelfMath, Capability::Math);
        let bit = operands(IntegralFlag::SelfBit, Capability::Bit);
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
        if !OPS
            .iter()
            .any(|it| self.slots.of(it.op).iter().any(|slot| slot.assign))
        {
            self.deny_flags(&[IntegralFlag::Assign], |_| {
                return "assign adds an assignment beside each binary operator \
                    with a `Self` output, and this configuration generates \
                    none"
                    .to_string();
            });
        }
        return self.check_denied();
    }

    /// Whether you turned `flag` on or off, and where.
    pub(crate) fn explicit_flag(
        &self,
        flag: IntegralFlag,
    ) -> Option<(bool, Span)> {
        return self
            .root
            .flag(flag)
            .or_else(|| self.overlay.explicit_flag(flag));
    }

    /// Where you wrote `flag`.
    pub(crate) fn explicit_span(
        &self,
        flag: IntegralFlag,
    ) -> Span {
        return self
            .explicit_flag(flag)
            .map_or_else(Span::call_site, |(_, span)| span);
    }

    /// The first of `flags` that you turned on.
    fn first_explicit_on(
        &self,
        flags: &[IntegralFlag],
    ) -> Option<(IntegralFlag, Span)> {
        return flags.iter().find_map(|&flag| {
            return match self.explicit_flag(flag) {
                Some((true, span)) => Some((flag, span)),
                _ => None,
            };
        });
    }

    /// Turns off `flags` because the type can't have them. If you turned one on
    /// yourself, that is an error, and `message` says why. A `without` of it is
    /// fine (ADR 0022).
    pub(crate) fn deny_flags(
        &mut self,
        flags: &[IntegralFlag],
        message: impl Fn(IntegralFlag) -> String,
    ) {
        if self.denied.is_none()
            && let Some((flag, span)) = self.first_explicit_on(flags)
        {
            self.denied = Some((span, message(flag)));
        }
        self.flags.clear(flags);
    }

    /// Stops the build if you turned on a flag that the type can't have.
    pub(crate) fn check_denied(&self) -> syn::Result<()> {
        return match &self.denied {
            Some((span, reason)) => span.fail(reason),
            None => Ok(()),
        };
    }

    /// Stops the build for settings that need an integer or a float, if the
    /// type is the other one.
    fn check_kind_settings(&self) -> syn::Result<()> {
        match self.kind {
            Kind::Int => {
                if let Some(span) = self.math_span {
                    return span.fail(
                        "math selects the float math provider; integer domain \
                        functions are always available",
                    );
                }
                if let Some((flag, span)) =
                    self.first_explicit_on(IntegralFlag::FLOAT_ONLY_FLAGS)
                {
                    let name = flag.name();
                    return span.fail(format!("{name} requires a float type"));
                }
            }
            Kind::IeeeFloat | Kind::TotalFloat | Kind::NormalizedFloat => {
                if let Some(overlay) =
                    self.overlay.iter().find(|it| !it.accepts_float())
                {
                    return overlay.span().fail(
                        "float types support only the int, point, and \
                        checked overlays",
                    );
                }
                if let Some((storage, span)) = self.wide.storage
                    && storage != Storage::Default
                {
                    return span.fail(format!(
                        "storage = {} requires an integer type",
                        storage.name()
                    ));
                }
                if let Some((flag, span)) =
                    self.first_explicit_on(IntegralFlag::INT_ONLY_FLAGS)
                {
                    let name = flag.name();
                    return span
                        .fail(format!("{name} requires an integer type"));
                }
            }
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
        self.settle_proven(raw)?;
        self.settle_float_zeros()?;
        self.check_denied()?;
        self.settle_default()?;
        let rejects =
            self.validation.has_validation() || self.wide.panic_at.fallible();
        zz::reject_needless_error(
            &self.wide.error,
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
        if self.flags.has(IntegralFlag::DefaultOrPanic) {
            let span = self.explicit_span(IntegralFlag::DefaultOrPanic);
            if let Some(derive) = &self.derived_default {
                return derive.fail(
                    "`with = default_or_panic` generates `Default`; remove \
                    `#[derive(Default)]`",
                );
            }
            if !admitted {
                return span.fail(format!(
                    "`default_or_panic` would always panic: the domain does \
                    not admit {zero}"
                ));
            }
            if !callbacks {
                return span.fail(format!(
                    "`default_or_panic` is for functions in the domain; it \
                    admits {zero}, so use `#[derive(Default)]`"
                ));
            }
            return Ok(());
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
                domain; use `with = default_or_panic` for a `Default` that panics when \
                validation rejects {zero}, or implement `Default` by hand"
            ));
        }
        return Ok(());
    }

    /// Turns on proofs for integers, unless you turned them off. Under
    /// `checked` there are none, because every result is checked.
    fn settle_proven(
        &mut self,
        raw: Num,
    ) -> syn::Result<()> {
        if self.wide.panic_at.fallible() {
            if let Some(item) = self.prove.first() {
                return item.name.fail(
                    "the `checked` overlay validates every result and takes \
                    no `prove`",
                );
            }
            self.deny_flags(IntegralFlag::PROOFS, |_| {
                return "the `checked` overlay validates every result and \
                    takes no closure proofs"
                    .to_string();
            });
            return Ok(());
        }
        if !matches!(raw, Num::Int(_)) {
            return Ok(());
        }
        let proven = match self.explicit_flag(IntegralFlag::Proven) {
            Some((false, span)) if !self.prove.is_empty() => {
                return span.fail(
                    "`prove` needs closure proofs; remove `without = proven`",
                );
            }
            Some((value, _)) => value,
            None => true,
        };
        if !proven
            && let Some((true, span)) =
                self.explicit_flag(IntegralFlag::MaxProofBudget)
        {
            return span.fail(
                "`max_proof_budget` needs closure proofs; remove `without = \
                proven`",
            );
        }
        self.flags.set(IntegralFlag::Proven, proven);
        return Ok(());
    }

    /// Turns off `-x` for unsigned integers.
    fn settle_neg(
        &mut self,
        raw: Num,
    ) {
        if matches!(raw, Num::Int(it) if !it.is_signed()) {
            self.flags.clear(IntegralFlag::NEG);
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
        self.deny_flags(&[IntegralFlag::BitAccess], |flag| {
            return format!(
                "{} splits an unsigned value into parts; {} is signed",
                flag.name(),
                raw.name(),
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
        self.deny_flags(&[IntegralFlag::CoreAscii], |flag| {
            let name = flag.name();
            return format!("{name} requires a u8 type");
        });
    }

    /// Turns off `Eq`, `Ord` and `Hash` for a float whose field is not private,
    /// because other code could store NaN.
    pub(crate) fn require_private_totality(&mut self) {
        self.deny_flags(IntegralFlag::TOTALITY_FLAGS, |flag| {
            let name = flag.name();
            return format!(
                "{name} on a float type requires a private value field"
            );
        });
    }

    /// Decides everything that doesn't depend on the primitive.
    pub(crate) fn resolve(&mut self) -> syn::Result<()> {
        if self.overlay.iter().any(Overlay::checks) {
            self.wide.panic_at = PanicAt::Nothing;
        }
        if self.kind == Kind::NormalizedFloat {
            let domain = self.validation.domain.take();
            self.validation.domain =
                Some(Domain::without_nan(domain, Span::call_site()));
        }
        self.resolve_non_zero()?;
        self.check_kind_settings()?;
        self.resolve_layers();
        self.settle_flags()?;
        self.settle_facet()?;
        return self.check_denied();
    }

    /// Decides whether to use `NonZero`. Only `without = non_zero` is allowed.
    /// `with` is an error, because the domain already says whether zero is
    /// valid.
    fn resolve_non_zero(&mut self) -> syn::Result<()> {
        let flag = IntegralFlag::NonZero;
        let on = self
            .root
            .flag(flag)
            .into_iter()
            .chain(
                self.overlay
                    .iter()
                    .filter_map(|it| it.settings().flag(flag)),
            )
            .find(|(on, _)| *on);
        if let Some((_, span)) = on {
            return span.fail(
                "`with = non_zero` is not supported; exclude zero in the \
                `domain` instead",
            );
        }
        self.non_zero = match self.explicit_flag(flag) {
            Some((false, _)) => NonZeroPolicy::Suppress,
            _ => NonZeroPolicy::Infer,
        };
        return Ok(());
    }

    /// Sets the flags, step by step: the defaults, then each overlay, then your
    /// own `with` and `without`. The last one wins.
    fn resolve_layers(&mut self) {
        self.flags = IntegralFlags::default();
        match self.kind {
            // Turned off again for unsigned integers (`settle_neg`).
            Kind::Int => {
                for &flag in IntegralFlag::NEG {
                    self.flags.set(flag, true);
                }
            }
            Kind::IeeeFloat | Kind::TotalFloat | Kind::NormalizedFloat => {
                self.apply_float_defaults();
            }
        }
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
            overlay.apply(&mut self.flags, &mut self.primitive, all);
        }
        self.root.apply(&mut self.flags);
    }

    /// Turns off what doesn't go together, such as sorting for numbers that
    /// start again at the beginning.
    fn settle_flags(&mut self) -> syn::Result<()> {
        if self.kind != Kind::Int {
            // The `int` overlay also turns on flags for integers.
            self.flags.clear(IntegralFlag::INT_ONLY_FLAGS);
            self.apply_float_totality();
            if self.kind == Kind::TotalFloat {
                self.deny_flags(&[IntegralFlag::PrimitiveLeft], |_| {
                    return "primitive_left requires primitive equality, which \
                            total_float does not use"
                        .to_string();
                });
            }
        }

        if self.overlay.is_circular() {
            if IntegralFlag::COUNTER.iter().any(|it| self.flags.has(*it)) {
                let span = self.overlay.conflict_span(&[OverlayKind::Counter]);
                return span.fail(
                    "the counter API steps through a linear order, which \
                    circular overlays lack; remove `counter` or the circular \
                    overlay",
                );
            }
            self.deny_flags(IntegralFlag::ORDERING, |_| {
                return "circular overlays do not support linear ordering"
                    .to_string();
            });
            // There is no nearest value without an order.
            self.flags.clear(IntegralFlag::CLAMPED);
        }

        while let Some((flag, needed)) =
            self.flags.unmet(IntegralFlag::REQUIRES)
        {
            self.deny_flags(&[flag], |_| needs(flag, needed));
        }

        self.settle_nightly()?;
        self.settle_step()?;

        if !self.ty_out.is_self() {
            self.deny_flags(&[IntegralFlag::Assign], |_| {
                return "produce cannot generate assignment operators"
                    .to_string();
            });
        }

        if self.wide.panic_at.fallible() {
            self.settle_panic_at();
        }

        return Ok(());
    }

    /// Decides where the functions of `float_math` come from. With `nightly`
    /// they come from `core`. Without `nightly` or `math` there are none.
    fn settle_nightly(&mut self) -> syn::Result<()> {
        if self.kind == Kind::Int {
            return Ok(());
        }
        if self.flags.has(IntegralFlag::Nightly) {
            if let Some(span) = self.math_span {
                return span.fail(
                    "`with = nightly` reads float math from \
                    `::core::fNN::math`; remove `math`",
                );
            }
            self.math = MathProvider::Nightly;
        }
        if self.math == MathProvider::Core {
            self.deny_flags(&[IntegralFlag::FloatMath], |flag| {
                return format!(
                    "{} needs a math provider; add `math = std` or \
                    `with = nightly`",
                    flag.name(),
                );
            });
        }
        return Ok(());
    }

    /// Checks the `step` overlay, and turns on `Step`. It needs a nightly
    /// compiler and a domain without your own functions. It can't be used with
    /// `checked`, because a step can't return an error.
    fn settle_step(&mut self) -> syn::Result<()> {
        let Some(span) = self.overlay.step_span()
        else {
            return Ok(());
        };
        if !self.flags.has(IntegralFlag::Nightly) {
            return span.fail(
                "the `step` overlay implements the nightly `Step`; add \
                `with = nightly`",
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
        self.flags.set(IntegralFlag::Range, true);
        return Ok(());
    }

    /// Turns off what `checked` rules out: `+=`, `float_math` and
    /// `default_or_panic`, which would have to panic.
    fn settle_panic_at(&mut self) {
        self.deny_flags(&[IntegralFlag::FloatMath], |flag| {
            return format!(
                "{} returns `Self` from results it would have to panic on; \
                the `checked` overlay leaves it out",
                flag.name(),
            );
        });
        self.deny_flags(&[IntegralFlag::DefaultOrPanic], |flag| {
            return format!(
                "{} panics when validation rejects the default, which the \
                `checked` overlay rules out",
                flag.name(),
            );
        });
        self.deny_flags(&[IntegralFlag::Assign], |flag| {
            return format!(
                "{} cannot report failure; the `checked` overlay removes \
                assignment operators",
                flag.name(),
            );
        });
    }

    /// Whether something is `const`, by the `konst` setting.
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
            || (self.flags.has(IntegralFlag::FnNext)
                && self.konst_for(&[Konsts::Value]))
            || (self.flags.has(IntegralFlag::Range)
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

    /// Whether the type gets a macro for literals. By default only if it has a
    /// domain, so that there is something to check. The macro needs a `const`
    /// `try_make`.
    pub(crate) fn lit_macro(&self) -> syn::Result<bool> {
        let const_try_make = self.try_make_konst();
        return self.lit.resolve(
            self.explicit_flag(IntegralFlag::LitMacro),
            const_try_make,
            "`lit_macro` needs a const `try_make`, which `konst = none` turns \
            off; change `konst` or add `without = lit_macro`",
            const_try_make && self.validation.has_validation(),
        );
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
                Key::With => self.root.parse(rest, true)?,
                Key::Without => self.root.parse(rest, false)?,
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
                Key::LitName | Key::LitPath => {
                    return self.lit.parse_attr(attr, rest);
                }
                Key::Prove => {
                    self.prove = zz::one_or_list::<ProveItem>(rest)?.collect();
                }
                Key::Produce => self.ty_out = rest.parse()?,
                Key::Overlay => self.overlay = rest.parse()?,
                _ => return Ok(false),
            };

            return Ok(true);
        });
    }

    /// For `#[typekin::sequential]` and so on, in tests.
    #[cfg(test)]
    pub(crate) fn parse_with_overlay(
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
        let overlay = Overlays::one(Overlay::from_name(overlay));
        return Self::parse_all(input, kind, overlay, Site::FixedOverlay);
    }

    fn parse_all(
        input: ParseStream,
        kind: Kind,
        overlay: Overlays,
        site: Site,
    ) -> syn::Result<Self> {
        let mut this = Self {
            kind,
            overlay,
            written: Written::of(input),
            ..Default::default()
        };
        this.parse_attrs(input, site)?;
        this.resolve()?;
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
        return Self {
            wide: TypeWide {
                konst: Konst::None,
                ..Default::default()
            },
            ..Default::default()
        };
    }
}

impl Debug for Cfg {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return f.debug_struct("IntegralCfg").finish_non_exhaustive();
    }
}

impl HideCfg for Cfg {
    fn hide_in(&self) -> &HideIn {
        return &self.hide_in;
    }

    fn human_readable(&self) -> bool {
        return self.flags.has(IntegralFlag::HumanReadable);
    }

    fn written(&self) -> &Written {
        return &self.written;
    }
}

impl Parse for Cfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        return Self::parse_root(input, Kind::Int);
    }
}
