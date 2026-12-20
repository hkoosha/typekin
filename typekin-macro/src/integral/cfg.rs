use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::fmt::{
    Debug,
    Formatter,
};
use std::path::PathBuf;
use std::sync::Mutex;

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
use toml_edit::{
    Document,
    Item,
};

use crate::domain::float::MathProvider;
use crate::domain::syntax::Domain;
use crate::integral::conv::Produce;
use crate::integral::flags::{
    IntegralFlag,
    IntegralFlags,
};
use crate::integral::impls::explicit_float_order;
use crate::integral::overlay::{
    Arithmetic,
    Overlay,
    OverlayKind,
    Overlays,
    RhsKind,
    Slot,
    Slots,
};
use crate::integral::proof::ProveItem;
use crate::marker_tree;
use crate::zmachinery::facet::base::Facet;
use crate::zmachinery::zz_flags::{
    Flag,
    FlagSettings,
    needs,
};
use crate::zmachinery::zz_forward::Table;
use crate::zmachinery::zz_friend::{
    Capability,
    FLOAT,
    Friend,
    INTEGRAL,
    any_friend_has,
    check_typekin,
    check_via,
    check_within,
    upsert_friend,
};
use crate::zmachinery::zz_hide::{
    HideCfg,
    HideIn,
    Written,
};
use crate::zmachinery::zz_lib as zz;
use crate::zmachinery::zz_lib::{
    Key,
    Konst,
    Konsts,
    Named,
    Site,
    ValidationCfg,
    derive_attr,
};
use crate::zmachinery::zz_lit::LitCfg;
use crate::zmachinery::zz_quote::quote;
use crate::zmachinery::zz_runner::MkErr;
use crate::zmachinery::zz_values::{
    N,
    Num,
    OPS,
    OpKind,
    OpSpec,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum NonZeroPolicy {
    #[default]
    Infer,
    Require,
    Suppress,
}

/// The entry point fixes the numeric family and comparison semantics.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Kind {
    #[default]
    Int,
    /// `float`: primitive equality and order; values keep the sign of zero.
    Float,
    /// `total_float`: `total_cmp` order and bitwise equality.
    TotalFloat,
    /// `normalized_float`: rejects NaN and stores `-0.0` as `+0.0`, so
    /// primitive and bitwise equality agree on every stored value.
    NormalizedFloat,
}

/// The same-type comparison traits, in derive order.
const COMPARISONS: [IntegralFlag; 4] = [
    IntegralFlag::PartialEq,
    IntegralFlag::Eq,
    IntegralFlag::PartialOrd,
    IntegralFlag::Ord,
];

/// What generated code may still panic on: `Nothing` under the `checked`
/// overlay, else `Anything`.
/// At `nothing`, an operation that could fail returns
/// `Result<T, Option<Raw>>` (`error = Name`: `Result<T, Name>`): `Some(raw)`
/// for an invalid result, `None` when there is no result (division by zero,
/// checked overflow), and a function that would have to panic is left out.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum PanicAt {
    /// Validation failures and arithmetic panic.
    #[default]
    Anything,
    /// Nothing panics: every failure is reported.
    Nothing,
}

impl Named for PanicAt {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Anything, "anything"),
        (Self::Nothing, "nothing"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = PanicAt::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

impl PanicAt {
    /// Whether operations that could fail return `Result` instead of
    /// panicking.
    pub(crate) fn fallible(self) -> bool {
        return self == Self::Nothing;
    }
}

/// `unsafe_code = allow | deny`: whether generated code may use `unsafe`
/// where it buys an optimization no safe form gives (ADR 0011).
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

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = UnsafeCode::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

impl UnsafeCode {
    /// The build switch overrides even an explicit `allow`. Only `build.rs`
    /// reads the variable: Cargo tracks it there, not during expansion.
    pub(crate) const DISABLED: bool = cfg!(typekin_no_unsafe);

    fn resolve(written: Option<Self>) -> Self {
        if Self::DISABLED {
            return Self::Deny;
        }
        if let Some(policy) = written {
            return policy;
        }
        let Some(directory) = std::env::var_os("CARGO_MANIFEST_DIR")
        else {
            return Self::Allow;
        };

        // Parse once per declaring package, not per type. rustc expands
        // one crate, but other macro hosts can serve several packages.
        static DEFAULTS: Mutex<BTreeMap<PathBuf, UnsafeCode>> =
            Mutex::new(BTreeMap::new());
        let mut defaults = DEFAULTS.lock().unwrap();
        return *defaults
            .entry(directory.into())
            .or_insert_with_key(|path| Self::from_manifest(path));
    }

    fn from_manifest(directory: &std::path::Path) -> Self {
        let Some(package) = manifest(directory)
        else {
            return Self::Allow;
        };
        let Some(lints) = package.get("lints")
        else {
            return Self::Allow;
        };
        if lints.get("workspace").and_then(Item::as_bool) != Some(true) {
            return Self::from_lints(lints);
        }

        // A package can be its own workspace root, name a root outside
        // its ancestors, or inherit from the nearest enclosing workspace.
        if let Some(workspace) = package.get("workspace") {
            return Self::from_workspace(workspace);
        }
        if let Some(path) = package
            .get("package")
            .and_then(|it| it.get("workspace"))
            .and_then(Item::as_str)
        {
            let root = manifest(&directory.join(path));
            if let Some(workspace) =
                root.as_ref().and_then(|it| it.get("workspace"))
            {
                return Self::from_workspace(workspace);
            }
        }
        else {
            for ancestor in directory.ancestors().skip(1) {
                if let Some(root) = manifest(ancestor)
                    && let Some(workspace) = root.get("workspace")
                {
                    return Self::from_workspace(workspace);
                }
            }
        }
        panic!(
            "cannot find the workspace lints for {}",
            directory.display()
        );
    }

    fn from_workspace(workspace: &Item) -> Self {
        return workspace.get("lints").map_or(Self::Allow, Self::from_lints);
    }

    /// Cargo accepts a level or a table with `level` and `priority`.
    fn from_lints(lints: &Item) -> Self {
        let Some(lint) = lints
            .get("rust")
            .and_then(|rust| rust.get(Key::UnsafeCode.name()))
        else {
            return Self::Allow;
        };
        let level = lint.get("level").unwrap_or(lint).as_str();
        return if level == Some(Self::Allow.name()) {
            Self::Allow
        }
        else {
            Self::Deny
        };
    }
}

fn manifest(directory: &std::path::Path) -> Option<Document<String>> {
    let path = directory.join("Cargo.toml");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return None;
        }
        Err(error) => panic!("cannot read {}: {error}", path.display()),
    };
    let document = Document::parse(text).unwrap_or_else(|error| {
        panic!("cannot parse {}: {error}", path.display())
    });
    return Some(document);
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

/// `round = half_away | floor | ceil`: how a `Rescale` friend's value
/// rounds where it falls between two integers of the target.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Round {
    /// To the nearer integer, a tie away from zero.
    #[default]
    HalfAway,
    /// Toward negative infinity.
    Floor,
    /// Toward positive infinity.
    Ceil,
}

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

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = Round::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

/// `storage = default | enum | narrow | niche | pattern`: what the private
/// value field holds. Omitted, typekin chooses: enum storage where its
/// default applies, else `default`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Storage {
    /// The primitive, or `NonZero` for a domain without zero; never enum
    /// storage.
    Default,
    /// An enum over the domain's hull, so that rustc and LLVM know it.
    /// `ENUM_STORAGE_MAX` bounds both explicit and automatic enum storage.
    Enum,
    /// The narrowest primitive of the raw type's signedness that holds the
    /// domain's hull: `size_of` changes.
    Narrow,
    /// `NonZero` with an excluded value moved onto 0 (ADR 0012): `Option`
    /// keeps the size, reads decode.
    Niche,
    /// A pattern type over the domain's hull (U6): nightly `pattern_types`,
    /// `unsafe_code = allow`.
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

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = Storage::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

/// What a form does with a body that may fail.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Translation {
    /// The body's value is the form's output: nothing can fail, or the
    /// form returns the `Result`.
    Pass,
    /// A failure panics.
    Unwrap,
}

/// How a form whose body `fails` (an invalid result, or none) turns it into
/// its output; `None` when no such form is generated. Without `checked` a
/// failure panics. Under it a form returns the `Result`, unless its output
/// is fixed (an assignment, `of`, `map`, `Step`): a function never changes
/// its signature with `checked`, so that form is left out.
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

/// The settings that hold for a whole wrapper: `konst`, the `checked`
/// overlay's `panic_at`, `error`, `unsafe_code`, `storage`, the failure
/// messages' `noun` and `message`, `Rescale`'s `round`, and the facet crate's
/// `external_path`.
#[derive(Default)]
pub(crate) struct WrapperWide {
    pub(crate) konst: Konst,
    /// What generated code may still panic on: `Nothing` under the
    /// `checked` overlay, else `Anything` (no key sets it).
    pub(crate) panic_at: PanicAt,
    /// `error = ...`: the error type of fallible results.
    pub(crate) error: zz::ErrorChoice,
    /// The resolved policy, including the build switch and crate default.
    pub(crate) unsafe_code: UnsafeCode,
    /// `storage = ...` with the span of its value; `None` lets typekin
    /// choose.
    pub(crate) storage: Option<(Storage, Span)>,
    /// `noun = "..."` and `message = "..."`.
    pub(crate) wording: zz::Wording,
    /// `round = ...` with the span of its value; `None` is the default,
    /// `half_away`.
    pub(crate) round: Option<(Round, Span)>,
    /// `external_path = PATH`: where to find the facet traits.
    pub(crate) external_path: Option<Path>,
}

impl WrapperWide {
    /// Parses the value of a wrapper-wide key; `false` for any other key.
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

    /// Takes the constness, `unsafe_code`, and wording of the `outer`
    /// family this wrapper is nested in. `panic_at` stays: no outer family
    /// has a `checked` overlay; so does `error`.
    pub(crate) fn embed(
        &mut self,
        outer: &Self,
    ) {
        self.konst = outer.konst;
        self.unsafe_code = outer.unsafe_code;
        self.wording = outer.wording.clone();
    }
}

/// The root configuration as it opens operator slots.
struct Level<'a> {
    flags: IntegralFlags,
    arithmetic: Arithmetic,
    produce: &'a Produce,
}

impl Level<'_> {
    /// The root's slot of `operator` for `rhs`, where its `math_*` flag is
    /// on. Its assignment exists beside it: a binary operator with a `Self`
    /// output, while `assign` is on.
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

#[derive(Default)]
pub(crate) struct Cfg {
    pub(crate) wide: WrapperWide,
    /// A packed record's integral core: no `of` and `try_of`, so no `Make`
    /// friendship of the record with itself (`packed::integral_cfg`).
    pub(crate) without_of: bool,
    /// The capabilities the wrapper's own primitive gets without being
    /// declared a friend: `Math`, `Bit` (integers), and `Rel`, as the
    /// overlays leave them. A declared friend adds to them.
    pub(crate) primitive: &'static [Capability],
    root: FlagSettings<IntegralFlag>,
    /// The first explicit `with` settlement turned off, and why
    /// (`deny_flags`); `check_denied` reports it at the flag.
    denied: Option<(Span, String)>,
    /// The `Default` taken from the item's `#[derive]`, which typekin
    /// generates instead.
    pub(crate) derived_default: Option<Path>,
    pub(crate) tree: Option<marker_tree::Cfg>,
    pub(crate) validation: ValidationCfg,
    pub(crate) friends: BTreeSet<Friend>,
    pub(crate) flags: IntegralFlags,
    pub(crate) non_zero: NonZeroPolicy,
    pub(crate) ty_out: Produce,
    pub(crate) overlay: Overlays,
    /// Every operator's slots, built after resolving friendships.
    pub(crate) slots: Slots,
    /// Set by bitflag, whose named values are `const` items built through
    /// `or_panic`: its validation must stay const-callable.
    pub(crate) const_validation_required: bool,
    /// Set by bitflag when the user declares the value type (`without =
    /// make_value`): typekin cannot add a derive to it.
    pub(crate) user_declared: bool,
    pub(crate) hide_in: crate::zmachinery::zz_hide::HideIn,
    /// The attribute's identifiers as written ([`HideCfg::written`]).
    pub(crate) written: Written,
    /// `lit_name` and `lit_path`.
    pub(crate) lit: LitCfg,
    /// `prove = [...]`: operations that must be proven closed.
    pub(crate) prove: Vec<ProveItem>,
    pub(crate) kind: Kind,
    /// `math = core | std | nightly` (floats only).
    pub(crate) math: MathProvider,
    /// The value field is not private: code outside the generated API can
    /// store any raw value in it (`owns_value`).
    pub(crate) visible_value: bool,
    math_span: Option<Span>,
    /// The verdict of failure messages when the validation's own would
    /// show a generated callback: packed sets it.
    pub(crate) verdict: Option<String>,
    /// What the type's text holds when it is no raw number: bitflag's
    /// `{Enum} names and hex bits`, which its value type's messages name.
    pub(crate) syntax: Option<String>,
    /// Why the validation has no `Within` form when the validation's own
    /// reason would name a generated callback: packed sets it.
    pub(crate) opaque: Option<crate::domain::within::Opaque>,
    /// The `Within` source form when validation is a generated callback,
    /// holding every value the type can hold: packed's claimed bits.
    pub(crate) source_form: Option<crate::domain::within::Form>,
    /// The facet crate this wrapper implements (ADR 0038, ADR 0041), at
    /// `external_path` or `::typekin::facet`.
    pub(crate) facet: Option<Facet>,
}

impl Cfg {
    pub(crate) fn requires_non_zero_storage(&self) -> bool {
        return match self.non_zero {
            NonZeroPolicy::Infer => self.validation.domain_excludes_zero(),
            NonZeroPolicy::Require => true,
            NonZeroPolicy::Suppress => false,
        };
    }

    /// Whether the value field holds only values typekin validated: it is
    /// private, the item is hidden (ADR 0013), and typekin declares it (a
    /// bitflag value type the user declares is not). Whatever trusts a
    /// stored value reads this: the storage's assumed hull (U1) and
    /// rewritten storage (enum, narrow, niche, pattern), unchecked
    /// arithmetic (U3), closure and structural proofs (`proven` and the
    /// checks they remove), the bounds `Maker::held` converts within, the
    /// published `Within` form and table, and the float queries a domain
    /// decides.
    pub(crate) fn owns_value(&self) -> bool {
        return !self.visible_value
            && !self.user_declared
            && self.hide_in != HideIn::Off;
    }

    /// The verdict of failure messages: the override, else validation's.
    pub(crate) fn verdict(&self) -> Option<String> {
        return self.verdict.clone().or_else(|| self.validation.verdict());
    }

    /// The failure messages of `ty`, whose raw type is `raw`.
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

    /// An integral another family embeds (a bitflag's value type, a packed
    /// record) takes the outer `external` and `external_path`.
    pub(crate) fn embed_facet(
        &mut self,
        facet: bool,
        external_path: Option<Path>,
    ) -> syn::Result<()> {
        self.wide.external_path = external_path;
        self.flags.set(IntegralFlag::External, facet);
        return self.settle_facet();
    }

    /// Resolve the facet crate after flag layers or embedding have settled.
    fn settle_facet(&mut self) -> syn::Result<()> {
        let enabled = self.flags.has(IntegralFlag::External);
        self.facet = Facet::of(enabled, self.wide.external_path.as_ref())?;
        return Ok(());
    }

    /// Only the nightly facet can replace an inherent `const fn`.
    pub(crate) fn const_facet(&self) -> bool {
        return self.facet.is_some() && self.konst_for(&[Konsts::Facet]);
    }

    /// `BITS` follows the always-const reads of `core_bits`.
    pub(crate) fn inherent_bits(&self) -> bool {
        return self.flags.has(IntegralFlag::CoreBits)
            && !(self.facet_inline_bodies()
                && self.konst_for(&[Konsts::Facet]));
    }

    /// The flag granting `table`'s facet traits. Stable const methods
    /// also stay inherent, row by row, beside the generic impls.
    pub(crate) fn facet_forwards(
        &self,
        table: Table,
    ) -> Option<IntegralFlag> {
        // `FloatMath: CoreFloat`. Turning off the latter must neither
        // re-enable its API nor silently drop the former's non-const rows.
        if table == Table::FloatMath && !self.flags.has(IntegralFlag::CoreFloat)
        {
            return None;
        }
        let flag = IntegralFlag::of_table(table);
        return (self.facet_inline_bodies() && self.flags.has(flag))
            .then_some(flag);
    }

    /// `TryIntoPrim` needs every target, unlike bitflag value types.
    /// Its methods remain available to generic callers in both facet
    /// modes; only the const facet replaces the inherent conversions.
    pub(crate) fn facet_conversions(&self) -> bool {
        return self.facet.is_some()
            && self.flags.has(IntegralFlag::TryInto)
            && self.flags.has(IntegralFlag::IntoFloat);
    }

    pub(crate) fn inherent_try_into(&self) -> bool {
        return self.flags.has(IntegralFlag::TryInto)
            && !(self.facet_conversions() && self.konst_for(&[Konsts::Facet]));
    }

    /// Whether all three successor operations support `Counter`'s fixed
    /// signatures. Stable const successors stay inherent as well.
    pub(crate) fn facet_counter(&self) -> bool {
        return self.facet_inline_bodies()
            && self.flags.has(IntegralFlag::FnNext)
            && self.flags.has(IntegralFlag::FnSaturatingNext)
            && self.flags.has(IntegralFlag::FnCheckedNext);
    }

    /// `external` where the generated bodies are the facet crate's default methods:
    /// no `checked` (at `nothing`, failures are results).
    fn facet_inline_bodies(&self) -> bool {
        return self.facet.is_some() && !self.wide.panic_at.fallible();
    }

    /// Whether same-type `==` is a derived `PartialEq`, so that constants
    /// of the type match as patterns; the wrapper is then not its own
    /// `Rel` friend, whose impls would overlap the derive. Not where
    /// typekin cannot derive it: on a generic wrapper the derive would bound
    /// the parameters, the user declares the item, or the field is a
    /// pattern type, which has no `PartialEq`. `total_float` needs bitwise
    /// equality. These wrappers compare with themselves as a `Rel` friend.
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

    /// Whether typekin derives `Copy` and `Clone` on the item rather than
    /// writing them: not on a generic wrapper, where a derive would bound
    /// the parameters, nor on pattern storage, whose derived `Clone` would
    /// call the pattern type's `Clone`, which rustc 1.102 cannot
    /// instantiate (an internal compiler error).
    pub(crate) fn derives_copy_clone(
        &self,
        generic: bool,
    ) -> bool {
        return !generic && self.storage_span(Storage::Pattern).is_none();
    }

    /// Whether same-type ordering is structural too, so that `PartialOrd`
    /// (and on integers `Ord`) derives: `==` is, and the stored field
    /// orders as the raw value does. Niche storage encodes the value, so
    /// its order is not the raw order.
    pub(crate) fn structural_ord(
        &self,
        generic: bool,
    ) -> bool {
        return self.structural_eq(generic)
            && self.storage_span(Storage::Niche).is_none();
    }

    /// The `derive` (`derive_const` where the trait is const) of the
    /// same-type comparison `flag` (`PartialEq`, `Eq`, `PartialOrd`, `Ord`)
    /// where typekin derives it: `PartialEq` and `Eq` where `==` is
    /// structural, `PartialOrd` and `Ord` where ordering is
    /// (`structural_ord`). A float has no `Eq` or `Ord` to derive, and
    /// derives `PartialOrd` only off the targets of
    /// `impls::explicit_float_order`, where its methods are written out.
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

    /// Every same-type comparison typekin derives on the declaration
    /// (`derived_comparison`).
    pub(crate) fn derive_comparisons(
        &self,
        generic: bool,
    ) -> TokenStream {
        return COMPARISONS
            .iter()
            .filter_map(|it| self.derived_comparison(generic, *it))
            .collect();
    }

    /// The comparisons enum storage's enum derives: the wrapper's own,
    /// whose derives compare the enum, and `PartialEq` and `Eq` always,
    /// for the wrapper's other traits, which compare it as well.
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

    /// Build slots only for actual operands, after `fix_friendship` has
    /// added the primitive and generic `Self` capabilities. A generic
    /// wrapper uses the friend slot for `Self` to avoid overlapping impls.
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
                    Some(RhsKind::Amount),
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

    pub(crate) fn explicit_flag(
        &self,
        flag: IntegralFlag,
    ) -> Option<(bool, Span)> {
        return self
            .root
            .flag(flag)
            .or_else(|| self.overlay.explicit_flag(flag));
    }

    /// The span of an explicit setting of `flag`, else the call site.
    pub(crate) fn explicit_span(
        &self,
        flag: IntegralFlag,
    ) -> Span {
        return self
            .explicit_flag(flag)
            .map_or_else(Span::call_site, |(_, span)| span);
    }

    /// The first of `flags` explicitly turned on.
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

    /// Turns `flags` off for `message(flag)`. Settlement turns a flag that
    /// `with` can name off only through here, so that `check_denied`
    /// reports an explicit `with` of one; an explicit `without` of an
    /// absent flag stays accepted (ADR 0022).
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

    /// The pass after resolution, after settlement for the declaration,
    /// and before emission: the first explicit `with` that settlement
    /// turned off is an error at the flag, with its reason.
    pub(crate) fn check_denied(&self) -> syn::Result<()> {
        return match &self.denied {
            Some((span, reason)) => span.fail(reason),
            None => Ok(()),
        };
    }

    /// Kind-dependent configuration that does not depend on flag resolution.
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
            Kind::Float | Kind::TotalFloat | Kind::NormalizedFloat => {
                if let Some(refine) = &self.validation.refine {
                    return refine.span.fail(
                        "`refine` requires an integer type; narrow the float \
                        `domain` itself",
                    );
                }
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

    /// Float kind defaults, applied after the struct defaults and before
    /// overlays. Totality flags start on and are settled after the user's
    /// flags (`apply_float_totality`).
    fn apply_float_defaults(&mut self) {
        for &flag in IntegralFlag::FLOAT_DEFAULT_ON {
            self.flags.set(flag, true);
        }
        let nightly = matches!(
            self.explicit_flag(IntegralFlag::Nightly),
            Some((true, _))
        );
        self.flags.set(
            IntegralFlag::FloatMath,
            nightly || self.math != MathProvider::Core,
        );
    }

    /// With primitive equality, `Eq`, `Ord`, and `Hash` need a domain
    /// that rejects NaN, and one zero (`settle_float_zeros`).
    /// `total_float` orders every bit pattern instead, and
    /// `normalized_float` rejects NaN itself.
    fn apply_float_totality(&mut self) {
        if self.kind != Kind::Float || !self.validation.admits_nan() {
            return;
        }
        self.deny_flags(IntegralFlag::TOTALITY_FLAGS, |flag| {
            let name = flag.name();
            return format!(
                "{name} requires a NaN-free float type; use normalized_float, \
                which rejects NaN, or total_float, which orders it"
            );
        });
    }

    /// `-0.0` and `+0.0` compare equal, yet their reciprocals differ. A
    /// `float` admitting both has no `Eq`, `Ord`, or `Hash`, which would
    /// call them the same value. A `normalized_float` stores `-0.0` as
    /// `+0.0`, so its domain must admit both zeros or neither: validation
    /// and proofs then decide alike before and after normalization.
    fn settle_float_zeros(&mut self) -> syn::Result<()> {
        let Some(domain) = self.validation.float_domain()
        else {
            return Ok(());
        };
        let (negative, positive) =
            (domain.contains(-0.0), domain.contains(0.0));
        match self.kind {
            Kind::Float if negative && positive => {
                self.deny_flags(IntegralFlag::TOTALITY_FLAGS, |flag| {
                    let name = flag.name();
                    return format!(
                        "{name} requires a float domain that admits at most \
                        one zero: -0.0 and +0.0 compare equal yet differ; use \
                        normalized_float, which stores -0.0 as +0.0, or \
                        total_float, which orders them apart"
                    );
                });
            }
            Kind::NormalizedFloat if negative != positive => {
                let (admitted, rejected) = match positive {
                    true => ("+0.0", "-0.0"),
                    false => ("-0.0", "+0.0"),
                };
                let span = self.validation.domain.as_ref().map(|it| it.span);
                return span.unwrap_or_else(Span::call_site).fail(format!(
                    "normalized_float stores -0.0 as +0.0, so its domain must \
                    admit both zeros or neither, but it admits {admitted} and \
                    not {rejected}; add {{0.0}} or remove it with !{{0.0}}"
                ));
            }
            _ => {}
        }
        return Ok(());
    }

    /// Types the domains for the value type `raw`: once per declaration,
    /// before `settle`, by whoever learns the type first (the standalone
    /// entry, or the family embedding the core, which checks its own rules
    /// against the result before `integral::maker::ekran_with`).
    pub(crate) fn resolve_domain(
        &mut self,
        raw: Num,
    ) -> syn::Result<()> {
        return self.validation.resolve(raw, self.math);
    }

    /// Settles what depends on the declaration once its domain is resolved
    /// for `raw` (`resolve_domain`): checks that a primitive `produce`
    /// names it, then `Neg`'s, `bit_access`'s, `core_ascii`'s, `proven`'s,
    /// and `AsRef`'s defaults, and the `Default` typekin generates.
    pub(crate) fn settle(
        &mut self,
        raw: Num,
    ) -> syn::Result<()> {
        assert!(
            self.validation.resolved_for() == Some(raw),
            "typekin resolve-before-settle invariant violated"
        );
        self.ty_out.check_raw(raw)?;
        self.settle_neg(raw)?;
        self.settle_bit_access(raw);
        self.settle_ascii(raw);
        self.settle_proven(raw)?;
        self.settle_as_ref(raw);
        self.settle_float_zeros()?;
        self.check_denied()?;
        self.settle_default()?;
        let rejects =
            self.validation.has_validation() || self.wide.panic_at.fallible();
        zz::reject_needless_error(
            &self.wide.error,
            rejects,
            "a `domain`, a `valid` callback, or the `checked` overlay",
        )?;
        return Ok(());
    }

    /// The `Default` typekin generates, decided once the domain is resolved.
    /// A consumed `#[derive(Default)]` builds the primitive's zero without a
    /// runtime check, so validation must admit it: a domain holding zero at
    /// every pointer width, and no callbacks. `with = default_or_panic`
    /// validates zero at runtime instead, which only callbacks need.
    fn settle_default(&self) -> syn::Result<()> {
        let zero = match self.kind {
            Kind::Int => "0",
            Kind::Float | Kind::TotalFloat | Kind::NormalizedFloat => "0.0",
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
                    "`default_or_panic` is for `valid` callbacks; the domain \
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
                "`Default` cannot be derived with a `valid` callback; use \
                `with = default_or_panic` for a `Default` that panics when \
                validation rejects {zero}, or implement `Default` by hand"
            ));
        }
        return Ok(());
    }

    /// Closure proofs (`proven`) are on by default for every integer; their
    /// work (`Maker::proof_work`) bounds the operand parts each proof
    /// evaluates, which `max_proof_budget` (implied by `prove = [..]`)
    /// raises.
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

    /// `Neg` exists for signed integers and floats. Unsigned types drop the
    /// default, and asking for it is an error.
    pub(crate) fn settle_neg(
        &mut self,
        raw: Num,
    ) -> syn::Result<()> {
        if !matches!(raw, Num::Int(it) if !it.is_signed()) {
            return Ok(());
        }
        self.flags.clear(IntegralFlag::NEG);
        return Ok(());
    }

    /// The bit-access items split an unsigned value into parts: signed
    /// types turn them off, and asking for them is an error.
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

    /// The ASCII forwards exist for `u8` only: asking for them on another
    /// type is an error.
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

    /// A visible value field lets code outside the type store NaN, which
    /// would break `Eq`, `Ord`, and `Hash`; they default off, and asking for
    /// them is an error.
    pub(crate) fn require_private_totality(&mut self) {
        self.deny_flags(IntegralFlag::TOTALITY_FLAGS, |flag| {
            let name = flag.name();
            return format!(
                "{name} on a float type requires a private value field"
            );
        });
    }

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

    /// The `non_zero` storage policy: inferred from the domain unless
    /// `without = non_zero` suppresses it. Only packed requires it, after
    /// resolution; `with = non_zero`, at the root or in an overlay, is an
    /// error.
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

    /// The flag layers in order: defaults, kind defaults, each overlay
    /// (its says, then its body), then the root settings.
    fn resolve_layers(&mut self) {
        self.flags = IntegralFlags::default();
        match self.kind {
            // Signedness is known once the value field is: `settle_neg`.
            Kind::Int => {
                for &flag in IntegralFlag::NEG {
                    self.flags.set(flag, true);
                }
            }
            Kind::Float | Kind::TotalFloat | Kind::NormalizedFloat => {
                self.apply_float_defaults();
            }
        }
        let all: &'static [Capability] = match self.kind {
            Kind::Int => &[
                Capability::Math,
                Capability::Bit,
                Capability::Rel,
            ],
            Kind::Float | Kind::NormalizedFloat => &[
                Capability::Math,
                Capability::Rel,
            ],
            // Raw float equality merges signed zeros. A mixed comparison
            // would make equality non-transitive through the primitive.
            Kind::TotalFloat => &[Capability::Math],
        };
        self.primitive = all;
        for overlay in self.overlay.iter() {
            overlay.apply(&mut self.flags, &mut self.primitive, all);
        }
        self.root.apply(&mut self.flags);
    }

    /// What the layered flags rule out: float totality, linear ordering and
    /// the counter API on circular overlays, a trait whose required trait
    /// is off (`REQUIRES`), `range`, and assignment under `produce`.
    fn settle_flags(&mut self) -> syn::Result<()> {
        if self.kind != Kind::Int {
            // `int` restores the integer flag groups too; they have no
            // float surface. Explicit requests were checked above.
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
            // No linear order to clamp into.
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

        // A form whose output is fixed cannot report a failure.
        if translate(true, self.wide.panic_at, true).is_none() {
            self.settle_panic_at();
        }

        return Ok(());
    }

    /// What `with = nightly` turns on for floats: the float math provider
    /// `::core::fNN::math`, with `float_math` unless turned off. Without a
    /// provider, `float_math` is an error at the flag.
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

    /// The `step` overlay: `Step` (the overlay-only flag `range`) on a linear
    /// integer under `with = nightly`, without callbacks, whose step cannot
    /// report failure (`Step::forward` cannot return what the `checked`
    /// overlay reports). `Maker::plan_step` checks that the domain is one
    /// interval. Without the overlay there is no `Step`.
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
            return callback.fail(
                "the `step` overlay steps through the domain, which a \
                `valid` callback leaves unknown",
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

    /// What the `checked` overlay rules out: assignment operators, which
    /// cannot report failure, `float_math`, and the panicking
    /// `default_or_panic`.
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

    pub(crate) fn konst_for(
        &self,
        flags: &[Konsts],
    ) -> bool {
        return self.wide.konst.enables(flags);
    }

    /// An unvalidated `try_make` only wraps the primitive.
    pub(crate) fn try_make_konst(&self) -> bool {
        return !self.validation.has_validation()
            || self.konst_for(&[Konsts::TryMake]);
    }

    /// The shared constructors `or_panic` and `or_err` must support each
    /// constant caller. Named flags and unvalidated `make` need them even
    /// under `none`. Forwards have their own result constructors.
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

    /// Whether the literal macro (`zz_lit`) is generated. It evaluates
    /// `try_make` in a `const`, so it needs a const `try_make`; by default it
    /// is generated exactly when there is something to check at compile time.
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

    /// Root friends: `Math` also grants `Make`, and `Bit` for integers;
    /// `Bit` and `Within` also grant `Make`.
    pub(crate) fn parse_friends(
        input: ParseStream,
        kind: Kind,
    ) -> syn::Result<BTreeSet<Friend>> {
        let friends = match kind {
            Kind::Int => INTEGRAL.parse_list(input)?,
            Kind::Float | Kind::TotalFloat | Kind::NormalizedFloat => {
                FLOAT.parse_list(input)?
            }
        };
        check_via(&friends)?;
        check_within(&friends)?;
        check_typekin(&friends)?;
        return Ok(friends);
    }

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
                    self.friends = Self::parse_friends(rest, self.kind)?;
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

    #[cfg(test)]
    pub(crate) fn parse_with_overlay(
        input: ParseStream,
        overlay: OverlayKind,
    ) -> syn::Result<Self> {
        return Self::parse_kind_with_overlay(input, overlay, Kind::Int);
    }

    pub(crate) fn parse_float(input: ParseStream) -> syn::Result<Self> {
        return Self::parse_root(input, Kind::Float);
    }

    pub(crate) fn parse_total_float(input: ParseStream) -> syn::Result<Self> {
        return Self::parse_root(input, Kind::TotalFloat);
    }

    pub(crate) fn parse_normalized_float(
        input: ParseStream
    ) -> syn::Result<Self> {
        return Self::parse_root(input, Kind::NormalizedFloat);
    }

    fn parse_root(
        input: ParseStream,
        kind: Kind,
    ) -> syn::Result<Self> {
        let mut this = Self {
            kind,
            written: Written::of(input),
            ..Default::default()
        };
        this.parse_attrs(input, Site::Root)?;
        this.resolve()?;
        return Ok(this);
    }

    pub(crate) fn parse_kind_with_overlay(
        input: ParseStream,
        overlay: OverlayKind,
        kind: Kind,
    ) -> syn::Result<Self> {
        let mut this = Self {
            overlay: Overlays::one(Overlay::from_name(overlay)),
            kind,
            ..Default::default()
        };
        this.written = Written::of(input);
        this.parse_attrs(input, Site::FixedOverlay)?;
        this.resolve()?;
        return Ok(this);
    }

    pub(crate) fn parse_with_konst_unresolved(
        input: ParseStream
    ) -> syn::Result<Self> {
        let mut this = Self::without_konst();
        this.parse_attrs(input, Site::Nested)?;
        return Ok(this);
    }

    pub(crate) fn without_konst() -> Self {
        return Self {
            wide: WrapperWide {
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
