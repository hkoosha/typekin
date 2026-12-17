//! A text's configuration as parsed and validated: its flags (`TextFlag`),
//! `valid` callbacks, validation, `Cfg`, and the names it generates
//! (`TextName`).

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
use quote::ToTokens as _;
use syn::ext::IdentExt as _;
use syn::parse::{
    Parse,
    ParseStream,
};
use syn::spanned::Spanned;
use syn::{
    LitBool,
    LitStr,
    Path,
    Type,
};

use crate::integral::cfg::UnsafeCode;
use crate::marker_tree;
use crate::text::constraints::Constraints;
use crate::text::owner::alloc_path;
use crate::zmachinery::rt::base::Rt;
use crate::zmachinery::zz_carrier::{
    HANDLE,
    items_name,
};
use crate::zmachinery::zz_flags::{
    Flag,
    FlagRow,
    FlagSettings,
    Flags,
};
use crate::zmachinery::zz_friend::{
    Capability,
    Friend,
    TEXT,
    check_typekin,
};
use crate::zmachinery::zz_hide::{
    HideCfg,
    HideIn,
    Written,
    anchor_path,
};
use crate::zmachinery::zz_lib as zz;
use crate::zmachinery::zz_lib::{
    Form,
    Key,
    Konst,
    Konsts,
    Named as _,
};
use crate::zmachinery::zz_lit::LitCfg;
use crate::zmachinery::zz_names::NameKey;
use crate::zmachinery::zz_quote::quote;
use crate::zmachinery::zz_runner::{
    MkErr,
    ToCollection,
};
use crate::zmachinery::zz_values::FnName;

pub(crate) type TextFlags = Flags<TextFlag>;

/// A text `with`/`without` flag.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum TextFlag {
    Clone,
    Debug,
    /// `Default` through `try_make`, panicking when validation rejects
    /// `""`: for `valid` callbacks, which typekin cannot decide.
    DefaultOrPanic,
    Display,
    /// `FromStr` through `try_make`, for an owner built from a `&str`.
    FromStr,
    Hash,
    HumanReadable,
    /// The literal macro (`zz_lit`): `name!("lit")`, checked at compile
    /// time. Its default is `Cfg::lit_macro`'s.
    LitMacro,
    /// The runtime's traits (ADR 0038): `Typekin`, `Text`, and `TextEdit`
    /// instead of the inherent `String` methods.
    Rt,
    Serde,
}

impl Flag for TextFlag {
    const ROWS: &'static [FlagRow<Self>] = &[
        FlagRow::on(Self::Clone, "clone"),
        FlagRow::on(Self::Debug, "debug"),
        FlagRow::off(Self::DefaultOrPanic, "default_or_panic"),
        FlagRow::on(Self::Display, "display"),
        FlagRow::on(Self::FromStr, "from_str"),
        FlagRow::on(Self::Hash, "hash"),
        FlagRow::off(Self::HumanReadable, "human_readable"),
        FlagRow::off(Self::LitMacro, "lit_macro"),
        FlagRow::off(Self::Rt, "rt"),
        FlagRow::off(Self::Serde, "serde"),
    ];

    fn index(self) -> u32 {
        return self as u32;
    }
}

// Every row of `ROWS` is at its variant's index.
const _: () = {
    let rows = <TextFlag as Flag>::ROWS;
    let mut index = 0;
    while index < rows.len() {
        assert!(rows[index].flag as usize == index);
        index += 1;
    }
};

/// A text `valid` callback: `check`, a `fn(&str) -> bool`, or
/// `check -> Reason`, a `fn(&str) -> Result<(), Reason>` with `Reason:
/// Display`, whose reason the generated error carries and typekin's Serde
/// rejection appends (ADR 0007, G4). Typekin cannot see a callback's
/// signature, so the reason type is written here.
#[derive(Clone)]
pub(crate) struct TextCallback {
    pub(crate) path: Path,
    pub(crate) reason: Option<Type>,
}

impl Parse for TextCallback {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let path = input.parse()?;
        let reason = match input.peek(syn::Token![->]) {
            true => {
                input.parse::<syn::Token![->]>()?;
                Some(input.parse()?)
            }
            false => None,
        };
        return Ok(Self { path, reason });
    }
}

impl TextCallback {
    /// Whether the callback admits `value`, a `&str`.
    pub(crate) fn condition(
        &self,
        value: &TokenStream,
    ) -> TokenStream {
        let path = anchor_path(&self.path);
        return match self.reason {
            None => quote! { #path(#value) },
            Some(_) => {
                quote! { ::core::result::Result::is_ok(&#path(#value)) }
            }
        };
    }

    /// [`Self::condition`] in a `const fn`, which cannot drop a reason
    /// that needs a destructor: the result is forgotten instead (it holds
    /// nothing on success).
    pub(crate) fn const_condition(
        &self,
        value: &TokenStream,
    ) -> TokenStream {
        let path = anchor_path(&self.path);
        return match self.reason {
            None => quote! { #path(#value) },
            Some(_) => quote! {
                {
                    let __result = #path(#value);
                    let __admitted = ::core::result::Result::is_ok(&__result);
                    ::core::mem::forget(__result);
                    __admitted
                }
            },
        };
    }
}

/// `valid = check` or `valid = [a, check -> Reason]`. Every callback that
/// names a reason names the same type: the generated error carries one.
fn parse_callbacks(input: ParseStream) -> syn::Result<Vec<TextCallback>> {
    let callbacks = zz::one_or_list::<TextCallback>(input)?.vec();
    let mut reasons = callbacks.iter().filter_map(|it| it.reason.as_ref());
    if let Some(first) = reasons.next() {
        let first_text = first.to_token_stream().to_string();
        if let Some(other) =
            reasons.find(|it| it.to_token_stream().to_string() != first_text)
        {
            return other.fail(format!(
                "every reason callback of a text type names the same reason \
                type, which its error carries; the first names `{}`",
                first_text.replace(' ', ""),
            ));
        }
    }
    return Ok(callbacks);
}

/// What a text value must satisfy: `valid = [..]` callbacks or a
/// `domain = {..}` of literals. `Parse` rejects both together.
#[derive(Clone)]
pub(crate) enum TextValidation {
    None,
    Callbacks(Vec<TextCallback>),
    /// `domain = {}` stays valid: it admits no value.
    Values(Vec<LitStr>),
}

impl TextValidation {
    /// What validation demands, for failure messages: `rejected by
    /// {callbacks}` or `not in {"tcp", "udp"}`, each member in `str`'s
    /// `Debug` form whatever its literal's (ADR 0007); `None` without
    /// validation.
    fn verdict(&self) -> Option<String> {
        return match self {
            Self::None => None,
            Self::Callbacks(callbacks) => {
                Some(zz::rejected_by(callbacks.iter().map(|it| &it.path)))
            }
            Self::Values(values) => {
                let values = values
                    .iter()
                    .map(|it| format!("{:?}", it.value()))
                    .collect::<Vec<_>>();
                Some(format!("not in {{{}}}", values.join(", ")))
            }
        };
    }

    /// The reason type the callbacks name, if any does.
    pub(crate) fn reason(&self) -> Option<&Type> {
        return self.callbacks().iter().find_map(|it| it.reason.as_ref());
    }

    /// The `valid` callbacks, in declaration order.
    pub(crate) fn callbacks(&self) -> &[TextCallback] {
        return match self {
            Self::Callbacks(callbacks) => callbacks,
            Self::None | Self::Values(_) => &[],
        };
    }
}

#[derive(Clone)]
pub(crate) struct Cfg {
    pub(crate) konst: Konst,
    /// The explicit `with`/`without` settings.
    pub(crate) settings: FlagSettings<TextFlag>,
    pub(crate) std: bool,
    pub(crate) tree: Option<marker_tree::Cfg>,
    pub(crate) validation: TextValidation,
    /// `len`, `chars`, `forbid`, `allow`, `case`, and `parsed`, which
    /// combine with `valid` and exclude `domain` (ADR 0032, ADR 0033).
    pub(crate) constraints: Constraints,
    pub(crate) friends: BTreeSet<Friend>,
    pub(crate) flags: TextFlags,
    pub(crate) hide_in: crate::zmachinery::zz_hide::HideIn,
    /// The attribute's identifiers as written ([`HideCfg::written`]).
    pub(crate) written: Written,
    /// `error = Name`: the error of fallible results, zero-sized unless a
    /// callback names a reason.
    pub(crate) error: zz::ErrorChoice,
    /// `noun = "..."` and `message = "..."`.
    pub(crate) wording: zz::Wording,
    /// The runtime of `with = rt`, at `rt_path = PATH` or `::typekin::rt`.
    pub(crate) rt: Option<Rt>,
    /// `unsafe_code = allow | deny`: whether the type vouches for its
    /// published domain (`typekin::proof::Voucher`); text writes no other
    /// `unsafe`.
    pub(crate) unsafe_code: UnsafeCode,
    /// `lit_name` and `lit_path`.
    pub(crate) lit: LitCfg,
}

impl Cfg {
    pub(crate) fn konst_for(
        &self,
        flags: &[Konsts],
    ) -> bool {
        return self.konst.enables(flags);
    }

    /// Whether `konst = read` takes `const` from what calls code the user
    /// wrote: `valid` callbacks, or `parsed`'s `FromStr` (ADR 0010).
    pub(crate) fn read_skips(&self) -> bool {
        let user_code = !self.validation.callbacks().is_empty()
            || self.constraints.parsed.is_some();
        return self.konst.read_skips(user_code);
    }

    /// `::std::#path`, or `::alloc::#path` without `std`.
    pub(crate) fn alloc_path(
        &self,
        path: TokenStream,
    ) -> TokenStream {
        return alloc_path(self.std, path);
    }

    fn parse_values(input: ParseStream) -> syn::Result<Vec<LitStr>> {
        let values = zz::set::<LitStr>(input)?.vec();

        let mut seen = BTreeSet::new();
        for value in &values {
            if !seen.insert(value.value()) {
                return value.fail("duplicated text literal");
            }
        }

        return Ok(values);
    }

    fn parse_friends(
        &mut self,
        input: ParseStream,
    ) -> syn::Result<()> {
        let mut friends = BTreeSet::new();

        for friend in zz::one_or_list::<Friend>(input)? {
            TEXT.check(&friend)?;
            let has_make = friend.has(Capability::Make);

            if has_make && friend.conv.is_none() && friend.typekin.is_none() {
                return friend.ty.path().fail(
                    "text Make friend requires `conversion(Type) -> Make`",
                );
            }
            let span = friend.ty.path().span();
            if !friends.insert(friend) {
                return span.fail("duplicated text friend");
            }
        }
        check_typekin(&friends)?;
        TEXT.reject(&friends)?;

        self.friends = friends;
        return Ok(());
    }

    /// Fails at `rest` when a `valid` or `domain` is already set.
    fn check_no_validation(
        &self,
        rest: ParseStream,
    ) -> syn::Result<()> {
        if !matches!(self.validation, TextValidation::None) {
            rest.span()
                .fail("`valid` and `domain` cannot be used together")?;
        }
        return Ok(());
    }

    /// Fails at `span`, a key's value, when `domain` meets a constraint
    /// key: a literal domain already decides every value.
    fn check_domain_alone(
        &self,
        span: Span,
    ) -> syn::Result<()> {
        if matches!(self.validation, TextValidation::Values(_))
            && self.constraints.any()
        {
            span.fail(
                "`domain` lists every value; it cannot be combined with \
                `len`, `chars`, `forbid`, `allow`, `case`, or `parsed`",
            )?;
        }
        return Ok(());
    }

    pub(crate) fn has_validation(&self) -> bool {
        return !matches!(self.validation, TextValidation::None)
            || self.constraints.any();
    }

    /// Whether a rejection reports more than one static message or carries
    /// context beyond the value: declarative constraints, `parsed`, or a
    /// callback's reason. Such a type's `error = Name` is an enum, and its
    /// Serde rejection names the part that failed.
    pub(crate) fn reports_parts(&self) -> bool {
        return self.constraints.any() || self.validation.reason().is_some();
    }

    /// What validation demands, for the messages of panics and of the
    /// zero-sized error: a literal domain's verdict, or `not a T` for
    /// `parsed`, then `rejected by` each rejecting key and callback, joined
    /// by `or` as integral joins its domain and callbacks.
    pub(crate) fn verdict(&self) -> Option<String> {
        if let TextValidation::Values(_) = &self.validation {
            return self.validation.verdict();
        }
        let parsed = self.constraints.parsed.as_ref().map(|it| it.verdict());
        let mut rejecting = self
            .constraints
            .rejecting_keys()
            .into_iter()
            .map(|it| it.name().to_string())
            .collect::<Vec<_>>();
        let callbacks = self.validation.callbacks();
        if !callbacks.is_empty() {
            rejecting
                .push(zz::callback_names(callbacks.iter().map(|it| &it.path)));
        }
        let rejecting = (!rejecting.is_empty())
            .then(|| format!("rejected by {}", rejecting.join(", ")));
        let parts = parsed.into_iter().chain(rejecting).collect::<Vec<_>>();
        return (!parts.is_empty()).then(|| parts.join(" or "));
    }

    /// `rt_path` (`path`) only says where `with = rt` finds the runtime;
    /// under `rt`, the reads are as `const` as `Text`'s impl (`konst_rt`).
    fn settle_rt(
        &mut self,
        path: Option<&Path>,
    ) -> syn::Result<()> {
        self.rt = Rt::of(self.flags.has(TextFlag::Rt), path)?;
        return Ok(());
    }

    /// Whether the literal macro (`zz_lit`) is generated. Its check is a
    /// `const fn` by `konst_text_access`; by default it is generated
    /// exactly when the whole validation is typekin's own const code (a
    /// literal `domain` or declarative constraints): typekin cannot know
    /// whether a `valid` callback is `const`, and `parsed` calls
    /// `FromStr`, which is not.
    pub(crate) fn lit_macro(&self) -> syn::Result<bool> {
        let konst = self.konst_for(&[Konsts::TextAccess]) && !self.read_skips();
        let explicit = self.settings.flag(TextFlag::LitMacro);
        if let Some((true, span)) = explicit
            && konst
            && self.constraints.parsed.is_some()
        {
            return span.fail(
                "`lit_macro` checks the literal in a `const`, and `parsed` \
                calls `FromStr`, which is not const; remove `with = \
                lit_macro`",
            );
        }
        return self.lit.resolve(
            explicit,
            konst,
            "`lit_macro` needs a const literal check, which `konst = none`, \
            and `konst = read` beside `valid` callbacks, turn off; change \
            `konst` or add `without = lit_macro`",
            konst
                && self.has_validation()
                && self.validation.callbacks().is_empty()
                && self.constraints.parsed.is_none(),
        );
    }

    /// The `Default` typekin generates. `#[derive(Default)]` builds `""`
    /// without a runtime check, so the validation must admit it: no
    /// validation, a domain holding `""`, or declarative constraints whose
    /// `len` admits it. `with = default_or_panic` validates `""` at
    /// runtime instead, which only `valid` callbacks and `parsed` need:
    /// typekin decides every other validation here.
    pub(crate) fn check_default(
        &self,
        derive: Option<&Path>,
    ) -> syn::Result<()> {
        let opaque = !self.validation.callbacks().is_empty()
            || self.constraints.parsed.is_some();
        if let Some((true, span)) = self.settings.flag(TextFlag::DefaultOrPanic)
        {
            if let Some(derive) = derive {
                return derive.fail(
                    "`with = default_or_panic` generates `Default`; remove \
                    `#[derive(Default)]`",
                );
            }
            return match &self.validation {
                TextValidation::Values(values)
                    if !values.iter().any(|it| it.value().is_empty()) =>
                {
                    span.fail(
                        "`default_or_panic` would always panic: the domain \
                        does not admit \"\"",
                    )
                }
                _ if !self.constraints.admits_empty() => span.fail(
                    "`default_or_panic` would always panic: `len` does not \
                    admit \"\"",
                ),
                _ if opaque => Ok(()),
                _ => span.fail(
                    "`default_or_panic` is for `valid` callbacks and \
                    `parsed`; the validation admits \"\", so use \
                    `#[derive(Default)]`",
                ),
            };
        }
        let Some(derive) = derive
        else {
            return Ok(());
        };

        return match &self.validation {
            TextValidation::Values(values)
                if values.iter().any(|it| it.value().is_empty()) =>
            {
                Ok(())
            }
            TextValidation::Values(_) => derive.fail(
                "`Default` builds \"\", which the domain does not admit; \
                add \"\" to the domain or remove `Default`",
            ),
            TextValidation::Callbacks(_) => derive.fail(
                "`Default` cannot be derived with a `valid` callback; use \
                `with = default_or_panic` for a `Default` that panics when \
                validation rejects \"\", or implement `Default` by hand",
            ),
            TextValidation::None if self.constraints.parsed.is_some() => derive
                .fail(
                    "`Default` cannot be derived with `parsed`; use \
                    `with = default_or_panic` for a `Default` that panics \
                    when \"\" does not parse, or implement `Default` by hand",
                ),
            TextValidation::None if !self.constraints.admits_empty() => derive
                .fail(
                    "`Default` builds \"\", which `len` does not admit; \
                    remove `Default`",
                ),
            TextValidation::None => Ok(()),
        };
    }

    pub(crate) fn new(
        konst: Konst,
        std: bool,
    ) -> Self {
        return Self {
            konst,
            settings: FlagSettings::default(),
            std,
            tree: None,
            validation: TextValidation::None,
            constraints: Constraints::default(),
            friends: BTreeSet::new(),
            flags: Default::default(),
            hide_in: Default::default(),
            written: Written::default(),
            error: zz::ErrorChoice::Unit,
            wording: zz::Wording::default(),
            rt: None,
            unsafe_code: UnsafeCode::Allow,
            lit: LitCfg::default(),
        };
    }
}

impl Debug for Cfg {
    fn fmt(
        &self,
        formatter: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.debug_struct("TextCfg").finish_non_exhaustive();
    }
}

impl HideCfg for Cfg {
    fn hide_in(&self) -> &HideIn {
        return &self.hide_in;
    }

    fn human_readable(&self) -> bool {
        return self.flags.has(TextFlag::HumanReadable);
    }

    fn written(&self) -> &Written {
        return &self.written;
    }
}

impl Parse for Cfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut this = Self::new(Konst::default(), true);
        this.written = Written::of(input);
        let mut rt_path = None;

        zz::parse_inner(input, zz::Site::Text, |attr, rest| {
            match attr {
                Key::Std => this.std = rest.parse::<LitBool>()?.value,
                Key::Konst => {
                    this.konst = rest.parse()?;
                }
                Key::Error => this.error = zz::parse_error(rest)?,
                Key::UnsafeCode => {
                    this.unsafe_code = zz::parse_choice(rest)?;
                }
                Key::Noun | Key::Message => {
                    return this.wording.parse_attr(attr, rest);
                }
                Key::Valid => {
                    this.check_no_validation(rest)?;
                    // `valid = []` validates nothing, as no `valid`.
                    let callbacks = parse_callbacks(rest)?;
                    if !callbacks.is_empty() {
                        this.validation = TextValidation::Callbacks(callbacks);
                    }
                }
                Key::Domain => {
                    this.check_no_validation(rest)?;
                    let span = rest.span();
                    this.validation =
                        TextValidation::Values(Self::parse_values(rest)?);
                    this.check_domain_alone(span)?;
                }
                key if Constraints::takes(key) => {
                    let span = rest.span();
                    this.constraints.parse_attr(key, rest)?;
                    this.check_domain_alone(span)?;
                }
                Key::Friend => this.parse_friends(rest)?,
                Key::Tree => {
                    this.tree = Some(marker_tree::Cfg::parse_attribute(rest)?);
                }
                Key::RtPath => rt_path = Some(rest.parse::<Path>()?),
                Key::LitName | Key::LitPath => {
                    return this.lit.parse_attr(attr, rest);
                }
                Key::With => this.settings.parse(rest, true)?,
                Key::Without => this.settings.parse(rest, false)?,
                _ => return Ok(false),
            }

            return Ok(true);
        })?;
        this.settings.apply(&mut this.flags);
        this.constraints.check()?;
        this.settle_rt(rt_path.as_ref())?;

        return Ok(this);
    }
}

/// A name text generates.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum TextName {
    /// `__TextMake`: the friend protocol's trait.
    MakeTrait,
    /// `__Token`: the friend protocol's seal under `with = rt` (ADR 0038).
    Token,
    /// `EMPTY`: the empty text a consumed `#[derive(Default)]` builds.
    EmptyConst,
    /// A forward: its form and the method it forwards to.
    Fn(Form, FnName),
    /// `error = Name`: the error of fallible results, zero-sized or an
    /// enum of what failed. Only a chosen name is generated.
    Error,
    /// `text_values`: the literal domain a text type publishes for
    /// `typekin` friends.
    SourceValues,
    /// `text_length`: the inclusive byte-length bounds of a source's values
    /// (ADR 0032).
    SourceLength,
    /// `text_chars`: the characters a source's values hold, as sorted
    /// ranges of code points (ADR 0032).
    SourceChars,
    /// `raw`: the text, under this name on every text type.
    RawFn,
    /// `IMPLIED_{n}`: whether the `n`th `typekin` friend's
    /// published domain implies this one.
    TypekinImplied(usize),
    /// The private scan for the first character the character constraints
    /// reject: its byte offset.
    CharacterScan,
    /// The private cold function that names the character at a rejected
    /// offset and the constraint that rejects it.
    CharacterReport,
    /// The private check of a `&str`, `Result<(), Error>`: the whole
    /// validation `try_make` runs, which the ingress from a `&str` or a
    /// `String` runs before it builds the owner.
    Check,
    /// The private check of a `&str` whose characters before a byte offset
    /// pass, which an appending edit (`try_push`, `try_push_str`, `+`)
    /// calls with the old length.
    CheckFrom,
    /// The private check `Deserialize` runs on the `&str` or `String` it
    /// reads, with Serde's messages, before it builds the owner.
    CheckSerde,
    /// `parsed`: the value as its `parsed = T` (ADR 0033).
    Parsed,
    /// `literal`: the literal macro's const check, through the handle,
    /// which returns a proof of the literal's validity.
    LiteralCheck,
    /// `literal_proven`: the literal macro's constructor from that proof,
    /// through the handle, without validation.
    LiteralProven,
    /// `__{Type}Literal`: the proof, which only the check builds.
    LiteralProof,
    /// `text_owner`: the index of a source's owner (`TextOwner`), which a
    /// `&'static str` target checks (ADR 0031).
    SourceOwner,
    /// `__TextOwnerInto`: the private trait that converts a `typekin`
    /// friend's value to this text's owner (ADR 0031).
    OwnerTrait,
    /// `voucher`: whether a source vouches for what it publishes
    /// (`typekin::proof::Voucher`).
    VoucherFn,
    /// `{Type}Items`: the carrier, beside the item (ADR 0026).
    Items,
    /// `__TYPEKIN`: the handle, the carrier as the type's associated
    /// constant.
    Handle,
}

impl NameKey for TextName {
    type Owner = Ident;

    fn default_name(
        self,
        owner: &Ident,
    ) -> String {
        return match self {
            Self::MakeTrait => "__TextMake".to_string(),
            Self::Token => "__Token".to_string(),
            Self::EmptyConst => "EMPTY".to_string(),
            Self::Fn(form, function) => {
                format!("{}{}", form.prefix(), function.name())
            }
            Self::Error => format!("{}Error", owner.unraw()),
            Self::SourceValues => "text_values".to_string(),
            Self::SourceLength => "text_length".to_string(),
            Self::SourceChars => "text_chars".to_string(),
            Self::RawFn => "raw".to_string(),
            Self::TypekinImplied(index) => {
                format!("IMPLIED_{index}")
            }
            Self::CharacterScan => "rejected_character".to_string(),
            Self::CharacterReport => "reported_character".to_string(),
            Self::Check => "check".to_string(),
            Self::CheckFrom => "check_from".to_string(),
            Self::CheckSerde => "check_serde".to_string(),
            Self::Parsed => "parsed".to_string(),
            Self::LiteralCheck => "literal".to_string(),
            Self::LiteralProven => "literal_proven".to_string(),
            Self::LiteralProof => format!("__{}Literal", owner.unraw()),
            Self::SourceOwner => "text_owner".to_string(),
            Self::OwnerTrait => "__TextOwnerInto".to_string(),
            Self::VoucherFn => "voucher".to_string(),
            Self::Items => items_name(&owner.unraw().to_string()),
            Self::Handle => HANDLE.to_string(),
        };
    }

    /// The literal proof is exported beside the type.
    fn kept(self) -> bool {
        return self == Self::LiteralProof;
    }
}

impl From<FnName> for TextName {
    fn from(function: FnName) -> Self {
        return Self::Fn(Form::Regular, function);
    }
}

impl From<(Form, FnName)> for TextName {
    fn from((form, function): (Form, FnName)) -> Self {
        return Self::Fn(form, function);
    }
}
