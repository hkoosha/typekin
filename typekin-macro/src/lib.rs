extern crate core;

use syn::parse::{
    Parse,
    Parser as _,
};
use syn::{
    Item,
    ItemEnum,
    ItemStruct,
    ItemTrait,
};

use crate::storage::packed;
use crate::typ::integral::overlay::OverlayKind;
use crate::typ::{
    bitflag,
    integral,
    text,
};
use crate::typing::{
    friendship,
    marker_tree,
};
use crate::zmachinery::hide;
use crate::zmachinery::lib::Named as _;
use crate::zmachinery::values::F;

pub(crate) mod domain;
pub(crate) mod storage;
pub(crate) mod typ;
pub(crate) mod typing;
pub(crate) mod zmachinery;

#[cfg(test)]
mod ztests;

/// Generates a transparent primitive-integer newtype and its configured API.
///
/// # Inputs
///
/// - **Required item:** a tuple struct with exactly one primitive integer field.
///   Generic integral structs require that value field to be private.
/// - **Item attributes:** doc comments, lint attributes, and the
///   `#[derive]`s typekin leaves to the item (below); any other attribute,
///   a `#[repr]` included, is an error.
/// - All configuration arguments below are optional.
///
/// # Configuration
///
/// - `konst = none | stable_1_97 | nightly` selects a compiler baseline for
///   the whole declaration. Omit it for the highest supported stable level
///   at typekin's minimum Rust version (currently 1.97). An explicit pin
///   stays fixed when that minimum rises. Neither the build toolchain nor
///   Cargo features advance the selection.
///   - `stable_1_97` (Rust 1.97 or newer): constant validation, `try_make`,
///     counter successors and primitive forwards such as `rotate_left` and
///     `pow`. Operators and friend construction remain runtime calls.
///     Rust 1.98 through 1.100 add no further supported constant calls.
///   - `none`: disable configurable constness, including configurable reads,
///     for example when validation calls a runtime function. Numeric `raw`,
///     unvalidated `make` and `try_make`, required constants, and compile-time
///     proofs remain. Typekin never downgrades a call to fit a callback.
///   - `nightly`: also enable const traits, operators, friendship and
///     supported nightly primitives (including `total_cmp` with `const_cmp`
///     and unsigned carry/borrow methods with `const_unsigned_bigint_helpers`).
///     Enable the corresponding Rust feature gates and, in facet mode,
///     `typekin/facet_nightly`. This does not enable `with = nightly`.
/// - `domain = SET`, `domain = FUNCTIONS`, or `domain = SET & FUNCTIONS`, and
///   `error = () | Name`. `SET` combines ranges, rosters (`{1, 3}`), multiples (`mul(3)`), and
///   integer functions (`abs in ..=3`, `abs !in ..=3`, `count_ones in {1}`,
///   `ilog2 in 3..=5`, `is_power_of_two`) with `!`, `&`, `|`, and parentheses:
///   `domain = (1..12 | 87..) & !{10} & !mul(3)`. `FUNCTIONS` are your own,
///   called on the value and joined by `&`: `self::is_even(_)` (below).
/// - `refine`, written like `domain` and beside it: the accepted domain, a subset of `domain` that validation
///   checks while other types see `domain`
/// - `friend = SPEC | [SPEC, ...]`, where `SPEC` is
///   `conversion(Source) -> CAPABILITY | [CAPABILITY, ...]`, or
///   `[typekin] _(Source) [via Type] -> ...`
/// - `with = FLAG | [FLAG, ...]` and `without = FLAG | [FLAG, ...]`;
///   `with = nightly` permits every nightly-only item that is no constness
///   (`konst = nightly` stays separate): the `step` overlay,
///   `storage = pattern`, `funnel_shl`/`funnel_shr`, and for floats
///   `core::fNN::math`
/// - `without = external` and `external_path = PATH`: the expansion mode (below)
/// - `with = human_readable`: omit the reserved `__` prefix where generated
///   names keep it: the private module, and names the declaration's own
///   identifiers take (`__T` beside `struct W<T>`).
///   Use it to read expansions. This makes collisions with surrounding
///   names more likely; leave it off for normal use. Caller-supplied names
///   and strings are not rewritten.
/// - `produce = CALLBACK(_) -> Type`: operators output `CALLBACK(raw)`, the
///   raw result, computed with the slot's arithmetic but never validated as
///   `Self` (a point's difference need not be a position); the target
///   validates. `produce = P`, the type's primitive (`produce = f64`),
///   outputs the raw result itself
/// - `overlay = OVERLAY | [OVERLAY, ...]`
/// - `tree = NODE | [NODE | without = FLAGS, ...]`
/// - `unsafe_code = allow | deny`
/// - `storage = default | enum | narrow | niche | pattern`: what the private
///   value field holds (below)
/// - `round = half_away | floor | ceil`: how `Rescale` friends round
/// - `prove = OP | [OP, ...]`: operations that must be proven closed over the
///   domain (or, by enumeration, over the functions of a `u8` or `i8`),
///   each an operator by its `core::ops` method (`add`, `div(Rhs)`,
///   `bitand`, `neg`) or an integer `core_*` method (`abs`)
/// - `lit_name = IDENT` and `lit_path = crate::PATH::Type` for the literal
///   macro
/// - `noun = "words"` and `message = "words"`: failure messages in your own
///   words (below)
///
/// `OVERLAY` is `int`, `circular`, `delta`, `sequential`, `wrapping`, `point`,
/// `nominal`, `counter`, `limit`, `saturating`, `checked`, or `step`. An
/// overlay body accepts `with` and `without`. Overlays are layers over
/// typekin's defaults, applied in order: for each setting an overlay either
/// has a say (sets it on, off, or to a value) or has none (the layer below
/// shows through), and its body is part of its layer, on top of its own
/// settings. The root `with`/`without` is the top layer. A later overlay with
/// a say brings back what an earlier one removed (`[point, circular]` is
/// circular; `[circular, point]` keeps only `-`), and conflicts are checked
/// on the resolved result. The overlays alone decide which operators, `map`,
/// the counter API (`FIRST`, `next`, …), and the clamping constructors
/// exist, and whether `range` applies; no flag names them. A binary operator with a `Self` output gets its assignment (`^=`
/// beside `^`) while `assign` is on (the default); `without = assign` removes
/// them all, and `produce` other than `Self` and the `checked` overlay leave
/// them out (an explicit `with = assign` is then an error). `produce` and the
/// overlay's arithmetic apply to every right-hand side; a right-hand type with
/// an output or arithmetic of its own (`Current * Voltage` giving `Power`) is
/// written by hand as `impl Mul<Voltage> for Current`, which compiles beside
/// the generated operators. With the facet crate (the default), binary operators
/// share a generic impl over eligible operands: a concrete `Voltage<D>` still
/// works, but a caller's open-ended `impl<E: Extra> Mul<E>` can overlap it
/// (E0119).
/// `TREE` uses the [`tree`] node grammar, and a bracketed list also takes
/// the tree's `without`. Its
/// private `MarkerTreeRoot` seal stays generated, while its nodes are
/// re-exported beside the annotated item.
///
/// The item and its generated code live in a private module (by default
/// `__` plus the snake-cased type name) and are re-exported at the call
/// site, so the tuple constructor and a private field stay unreachable from
/// the defining module. No configuration turns this off: code that reached the
/// field could store a value outside the domain, which the generated code
/// trusts.
///
/// Every type has `raw()`, under that name: its value as the primitive.
///
/// The `checked` overlay makes generated code report every failure instead
/// of panicking. It selects no arithmetic, so it stands beside any other
/// overlay, in either order (`overlay = [sequential, checked]`); a
/// fixed-overlay macro takes no `overlay`, so such a type is written with
/// [`integral`] or [`float`]. Under it, every operator returns
/// `Result<Output, Option<Raw>>`: `Err(Some(raw))` for a result that fails
/// validation, `Err(None)` when there is no result (overflow, division by
/// zero, `MIN / -1`, a shift by `BITS` or more), and the compiler then
/// guarantees that the type's generated API cannot panic. Every operator
/// result is validated; closure proofs are off. Functions keep their
/// signatures, so those that would have to panic are left out: assignment
/// operators, `of` for friends that can fail (`try_of`, which every type
/// has, returns `Result<Self, Raw>` for every friend), `map` (`try_map`
/// remains), and the `core_*` and `float_math` functions returning a
/// validated `Self` that the domain does not close (`Neg`, `abs`, `signum`,
/// and a float's `min` and `max` remain where it does; `checked_*` and reads
/// remain). `of` stays
/// for `Within` friends (`via` friends included), whose values are proven
/// valid at compile time, and still constructs without a runtime check.
/// `Sum` and `Product` collect into the operators' `Result`.
/// `default_or_panic` is an error, and so is the `step` overlay where a
/// step can fail.
///
/// The `step` overlay implements the nightly `core::iter::Step`, so ranges
/// of the type iterate (the crate needs `#![feature(step_trait)]` and the
/// type `with = nightly`). Like `checked` it selects no arithmetic and
/// stands beside any other overlay. A domain must be one interval at every
/// pointer width: a step past it is `None` from `forward_checked`, the end
/// with the overflow flag from `forward_overflowing`, and from `forward`
/// what the overlay's arithmetic gives (a panic, or the end when
/// saturating). Holes, functions in the domain, circular overlays, and floats are
/// errors.
///
/// Validation always runs, in every build. Arithmetic overflow and shifts
/// past the bit width follow Cargo's `overflow-checks`, as in plain Rust:
/// they panic in debug builds and wrap in release builds, unless the release
/// profile sets `overflow-checks = true`; `/ 0` and `MIN / -1` panic in every
/// build. The `checked` overlay reports every failure as `Err` instead, in
/// every build.
///
/// Every operation that can fail has a checked form, named and typed as in
/// `core`: `checked_add(rhs)` returns `Option<T>`, where `T` is the
/// operation's output (`Self`, or the target of `produce`), and `None` for
/// overflow, division by zero, and a result that fails validation alike.
/// It takes every right-hand side its operator takes. `with = checked_all`
/// adds a checked form to the operations that cannot fail too. Besides it
/// there is one regular form: the trait impl where a trait exists (`a + b`,
/// `-a`, `a += b`; there is no inherent `add()`), otherwise the named
/// method (`pow()`, `ilog2()`), which keeps its own value type.
///
/// ```
/// use typekin::prelude::*;
///
/// #[typekin::integral(domain = ..=100)]
/// struct Percent(u8);
///
/// let ninety = Percent::try_make(90).unwrap();
/// assert_eq!(ninety.checked_add(ninety), None);
/// assert_eq!(ninety.checked_add(5u8).map(Percent::raw), Some(95));
/// assert_eq!((ninety + 5u8).raw(), 95);
/// ```
///
/// Panics name the type, what failed, and the validation as written, as
/// literals fixed at expansion: `IntervalMs: value not in 200..=60000`,
/// `Ticket: arithmetic overflow`. A panic is that literal alone, never
/// formatted and never carrying the value. `error = Name` generates error
/// types for the fallible results instead of the raw value and `()`,
/// without growing any `Result`: the enum `Name` (`Invalid(Raw)` where there
/// is validation, `Arithmetic` under `checked`) for `try_make`,
/// `try_map`, `try_of`, and operators under `checked`, and the zero-sized
/// `{Type}ParseError` for `FromStr`. `try_into_*` keeps `()`. Each has
/// `message()`, the panic literal, `Display`, and `core::error::Error`;
/// `error = Name` without anything to reject is an error. Every message
/// starts with that literal, and context only follows it after `: `: the
/// enum's `Display` appends the rejected value, and so does the rejection of
/// `with = serde`. Typekin's words never contain a quote or a backtick, so a
/// message can be matched with `starts_with` and embedded in a quoted field.
///
/// `noun = "retry limit"` words the messages for your users: it replaces
/// `{Type}: value` in the ingress message (`retry limit not in 1..=10`,
/// what `try_make`'s error, `of`, and Serde report) and `{Type}` in the
/// others (`retry limit: operation result not in 1..=10`, the literal
/// macro's `retry limit: literal not in 1..=10: 50`). `message = "..."`
/// replaces the whole ingress message and leaves the others to `noun`, or
/// to the type's name without it. Both are literals without a quote or a
/// backtick.
///
/// ```
/// #[typekin::integral(domain = 200..=60000, error = IntervalMsError)]
/// struct IntervalMs(u32);
///
/// let rejected = IntervalMs::try_make(70000).unwrap_err();
/// assert_eq!(rejected, IntervalMsError::Invalid(70000));
/// assert_eq!(rejected.message(), "IntervalMs: value not in 200..=60000");
/// assert_eq!(
///     rejected.to_string(),
///     "IntervalMs: value not in 200..=60000: 70000",
/// );
/// assert_eq!("soon".parse::<IntervalMs>(), Err(IntervalMsParseError));
///
/// #[typekin::integral(domain = 1..=10, noun = "retry limit", error = RetryLimitError)]
/// struct RetryLimit(u8);
///
/// let rejected = RetryLimit::try_make(50).unwrap_err();
/// assert_eq!(rejected.to_string(), "retry limit not in 1..=10: 50");
/// ```
///
/// `into_*` and `From` on the primitive (so `u8::from(digit)` and
/// `digit.into()`) cover every primitive that holds all values the type
/// can hold: with a private field, the domain's bounds decide, so
/// `domain = 0..=9` on a `u128` converts into `u8`. The other targets get
/// `try_into_*` and `TryFrom` (`u8::try_from(w)`, `w.try_into()`), with
/// `Error = ()`. `with = core_ascii` (a `u8` only) forwards the ASCII
/// methods: `is_ascii_digit`, `eq_ignore_ascii_case`, `escape_ascii`, and
/// the validated `to_ascii_uppercase` and `to_ascii_lowercase`.
///
/// Every declaration expands in one of three modes:
///
/// - **Facet, stable const** (the default): the type implements the
///   traits of `typekin-facet` at `::typekin::facet` (or at `external_path = PATH`) and
///   forwards to them wherever that costs no constness on stable: every
///   function that is `const` on stable without the facet crate stays an
///   inherent `const fn`. It needs `typekin`'s `facet` feature, on by default.
/// - **Facet, nightly** (`konst = nightly`): uses `const` facet traits
///   (`typekin`'s `facet_nightly` feature). A constant call stays inherent
///   when the corresponding trait is not const.
/// - **Inline** (`without = external`): the inline expansion, which names no
///   `typekin-facet` item; `external_path` beside it is an error.
///
/// Every mode publishes the type's domain and supports every proof
/// (`Within`, `Rescale`, `typekin` friends, packed fields, closure proofs),
/// so types of different modes prove each other. Import
/// `typekin::prelude::*` for the facet traits' methods (including checked
/// operators) and the domain traits `IntKin`, `FloatKin`, and `TextKin`. `From`,
/// ordinary operators, and inherent `const fn`s such as `byte0()` need no
/// import. A forward group the facet crate provides has every `checked_*` twin
/// of its rows, so a facet type can have a `checked_*` method that the
/// same type under `without = external` omits: inline, a twin exists only
/// where the forward can fail or `with = checked_all` asks. The facet crate's
/// friend protocols take a token private to the expansion; it limits which
/// types the type's protocol accepts, not whether their published
/// domains are trusted, which only the source's domain decides.
///
/// Every integer-backed type publishes its domain as the constant of
/// `typekin::proof::IntKin`, `DOMAIN: IntDomain<Self>`, in every mode. Its
/// extremes `DOMAIN.min()` and `DOMAIN.max()` are the smallest and the
/// largest valid value (per pointer width for `usize` and `isize`), built
/// without a runtime check. A type without a domain has the raw type's
/// extremes.
/// Typekin finds the extremes at expansion, for every type including
/// `nominal` and bitflag value types; beside functions in the domain, or for
/// one it cannot bound (`count_ones in {3}`, a float domain admitting only
/// NaN), both are `None`. `const { T::DOMAIN.min().unwrap() }` makes their
/// absence a compile error where a value is needed.
///
/// `DOMAIN.domain_dsl()` is the accepted domain as you would write it, for
/// people to read: the set, then the functions,
/// `(2..=4 | 8..10) & self::is_even(_)`. It is `None` only where the type
/// accepts every value.
///
/// ```
/// use typekin::prelude::*;
///
/// #[typekin::integral(domain = 1..=10 | 20..=30)]
/// struct Retries(u8);
///
/// assert_eq!(Retries::DOMAIN.min().map(Retries::raw), Some(1));
/// assert_eq!(Retries::DOMAIN.max().map(Retries::raw), Some(30));
/// assert_eq!(Retries::DOMAIN.domain_dsl(), Some("1..=10 | 20..=30"));
/// ```
///
/// What the set language cannot express, a function of your own can: a
/// `fn(Raw) -> bool`, called on the value, `_`. Its path needs a `::`
/// (`self::check(_)`, `Self::check(_)`, `super::check(_)`, `::other::check(_)`),
/// so it never meets a function of typekin's. A function only narrows the
/// whole domain, by `&`: typekin cannot see what it accepts, so
/// `1..9 | self::check(_)` and `!self::check(_)` are errors. The set is
/// checked first, wherever it is written, then the functions in order.
///
/// With `error = Name`, `rejected_by()` and `Display` name the first check
/// that rejects the value. They run the checks again to find it, so
/// validation itself pays nothing. For a function that has changed its
/// answer since, `Display` lists every check, as `message()` always does.
///
/// ```
/// const fn has_known_prefix(value: u32) -> bool {
///     return matches!(value / 100, 1 | 3);
/// }
///
/// #[typekin::integral(
///     domain = 100..=999 & self::has_known_prefix(_) & Self::is_assigned(_),
///     error = ExtensionError,
/// )]
/// struct Extension(u32);
///
/// impl Extension {
///     const fn is_assigned(value: u32) -> bool {
///         return value != 113;
///     }
/// }
///
/// fn main() {
///     let rejected = Extension::try_make(113).unwrap_err();
///     assert_eq!(rejected.rejected_by(), Some("is_assigned"));
///     assert_eq!(
///         rejected.to_string(),
///         "Extension: value rejected by is_assigned: 113",
///     );
/// }
/// ```
///
/// Where the domain (`refine`, if written) is one interval at every pointer
/// width, the type also gets the clamping constructors:
/// `make_clamped(raw) -> Self`, the valid value nearest to `raw`, and
/// `from_f64_clamped(f64) -> Option<Self>`, which rounds half away from
/// zero first and returns `None` only for NaN (the infinities clamp to the
/// ends). Both build without a runtime check and are const like `next`.
/// A domain with holes or functions, no domain, the
/// `nominal` and circular overlays, and bitflag value types get neither.
///
/// ```
/// #[typekin::integral(domain = -50..=50)]
/// struct Offset(i16);
///
/// assert_eq!(Offset::make_clamped(80).raw(), 50);
/// assert_eq!(Offset::from_f64_clamped(-2.5).map(Offset::raw), Some(-3));
/// assert_eq!(Offset::from_f64_clamped(f64::NEG_INFINITY).map(Offset::raw), Some(-50));
/// assert!(Offset::from_f64_clamped(f64::NAN).is_none());
/// ```
///
/// `FLAG` is an integral generation, operation, friendship, or storage
/// flag. `Math` expands to `Make` and `Bit` for integral friends,
/// and `Bit` implies `Make`; that `Make` validates the friend's value:
/// `of(friend)` panics on an invalid one and `try_of(friend)` returns it
/// (`Result<Self, Raw>`, or `error = Name`), with or without `checked`.
/// The type's own primitive is a friend without being declared: `Math`,
/// `Bit` (integers), and `Rel` under `int` and `wrapping`, `Rel` under
/// `limit`, nothing under the other overlays, and `Make` for an
/// unvalidated type. Declaring it (`friend = _(u8) -> Math`) adds
/// capabilities. Where the type compares with its primitive,
/// `with = primitive_left` also lets the primitive compare with the type
/// (`len > limit` beside `limit < len`); without the primitive's `Rel` the
/// flag is an error.
///
/// A non-generic type derives its same-type `PartialEq`, so its constants
/// match as patterns (`match status { TIMEOUT => .., _ => .. }`); its other
/// comparisons stay friend impls. Generic types, whose derive would bound
/// their parameters, compare with themselves through a handwritten impl and
/// do not match constants.
///
/// `_(Source) -> Within` constructs without validation once rustc has proven at
/// compile time that every value of `Source` (an integer-backed type, a bitflag
/// value type, a packed record, or a primitive integer) lies in the domain;
/// a failed proof is a compile error naming a counterexample. `Within`
/// implies `Make`, converts through the source's raw value, and takes no
/// explicit conversion. A float source is an error. A generic target proves
/// where it is instantiated (`cargo build` reports a failure) unless its
/// proof names none of its parameters, which `cargo check` then reports. A
/// typekin source counts only where its domain is vouched
/// (`DOMAIN.is_vouched()`, as every typekin type's is under
/// `unsafe_code = allow`): an unvouched source's value is validated,
/// panicking with the target's message, and under `checked` rejected at
/// compile time ("published domain not vouched for"). A source that
/// implements no `IntKin` does not compile.
///
/// Proofs read a source as `<Source as ::typekin::proof::IntKin>::DOMAIN`,
/// however it was imported, and run engines that `typekin-proof` compiles
/// once. The domain describes the API domain (`domain`, never `refine`), or
/// every raw value where the value field is visible or nothing is
/// validated:
///
/// - `signed()` and `bits()` describe the raw integer.
/// - `form()` is `Some(IntForm)` for a representable domain: the union
///   of its pieces, each an `IntPiece { lo, hi, step }` holding
///   `lo, lo + step, …, hi`, with ends in sign and magnitude (`IntValue`),
///   sorted by `lo`. `no_form()` explains `None`.
/// - `table()` gives membership for each 8-bit value (index `i + 128` for
///   signed values), or `None` for wider types or non-const validation.
/// - `min()`, `max()`, and `text()` are the extremes (above).
/// - `declaration()` identifies the declaration for its literal macro.
/// - `is_vouched()` says whether the type vouches for all of it.
///
/// Only the `unsafe fn` `IntDomain::vouched` builds a vouched domain, and
/// `Self` in `const DOMAIN: IntDomain<Self>` binds it to its type, so a
/// type cannot hand out trust in another's name. A hand-written
/// `impl IntKin for MyType` is allowed; a vouched domain in it is its
/// author's `unsafe` promise.
///
/// ```
/// #[typekin::integral(domain = ..=100)]
/// struct Percent(u8);
///
/// #[typekin::integral(domain = ..=255, friend = _(Percent) -> Within)]
/// struct Byte(u16);
///
/// fn main() {
///     assert_eq!(Byte::of(Percent::try_make(42).unwrap()).raw(), 42);
/// }
/// ```
///
/// The `typekin` marker, `friend = typekin _(Source) -> Make`, declares
/// that `Source` is a typekin type with a published domain. Construction
/// from it validates only what that domain does not already imply: each
/// conjunct of the target's validation is skipped where rustc proves the
/// source's domain implies it, so partial overlap is fine. `Within` is the
/// case where nothing is left. Checks are skipped only for a source that
/// vouches for its domain; an unvouched one is validated in full. A vouched
/// source's domain is trusted: a source value that user `unsafe` code built
/// outside its domain is not checked again (and is undefined behavior under
/// `unsafe_code = allow`). Primitive sources are errors.
///
/// ```
/// #[typekin::integral(domain = 1..=10)]
/// struct Small(u8);
///
/// #[typekin::integral(
///     domain = 1..=100 & !{50},
///     friend = typekin _(Small) -> Make,
/// )]
/// struct Score(u8);
///
/// fn main() {
///     assert_eq!(Score::of(Small::try_make(7).unwrap()).raw(), 7);
/// }
/// ```
///
/// `via Type` proves a friend that is no typekin type through one that is:
/// `friend = _(Reading) via Percent -> Within` converts a `Reading` into a
/// `Percent` with `Into` (so `impl From<Reading> for Percent`), and the
/// proof of `Percent` decides. `Type` may also be a primitive integer,
/// decided at expansion. `Rel` and `Math` beside it convert the same way,
/// and under `checked` the friend keeps `of`. `typekin` and
/// `Rescale` friends take `via` too (`typekin _(Reading) via Small -> Make`).
/// Whatever the conversion returns is a `Type`, trusted as far as `Type`
/// vouches, as every `Within` source is; `via` beside an explicit
/// conversion, on a primitive friend, without `Within`, `Rescale`, or
/// `typekin`, and outside integral targets is an error.
///
/// ```
/// #[typekin::integral(domain = ..=100)]
/// struct Percent(u8);
///
/// struct Reading(u8);
///
/// impl From<Reading> for Percent {
///     fn from(it: Reading) -> Self {
///         return Percent::try_make(it.0.min(100)).unwrap();
///     }
/// }
///
/// #[typekin::integral(
///     domain = ..=255,
///     overlay = checked,
///     friend = _(Reading) via Percent -> Within,
/// )]
/// struct Byte(u16);
///
/// fn main() {
///     let byte: Byte = Byte::of(Reading(180));
///     assert_eq!(byte.raw(), 100);
/// }
/// ```
///
/// `_(Source) -> Rescale` maps the source's hull linearly onto the
/// target's: `Percent::rescale(channel)` instead of
/// `((v * 100 + 127) / 255)` and an `expect`. The hull is the least and the
/// greatest value of a domain that must be one interval at every pointer
/// width on both sides: a primitive source's whole type (decided at
/// expansion), a typekin type's API domain from the domain it publishes
/// (proven by rustc, which reports a source with holes or a single value as
/// a compile error), and the target's domain, or its raw type without one.
/// A float source (`f32`, `f64`, or a float-backed type) is an error: a linear
/// map rounds in floating point. The value rounds half away from zero, or
/// as `round = floor | ceil` says for all `Rescale` friends of the
/// type, computed exactly in 128 bits (a 256-bit product where a span
/// exceeds 64 bits), so `u64` and `u128` sources never overflow. The result
/// is built without a runtime check, behind a `debug_assert!`; an unvouched
/// typekin source's result is clamped to the target's hull. `Rescale`
/// grants no `Make` (`of` would cast, not scale), converts through the
/// source's raw value (no explicit conversion), takes `via`, and keeps
/// `rescale` under `checked`. A target with `refine` (whose scale would
/// change as `refine` widens), functions in its domain, or holes rejects it.
///
/// ```
/// #[typekin::integral(domain = ..=255)]
/// struct Channel(u16);
///
/// #[typekin::integral(
///     domain = ..=100,
///     friend = [_(Channel) -> Rescale, _(u64) -> Rescale],
/// )]
/// struct Percent(u8);
///
/// fn main() {
///     let channel = Channel::try_make(128).unwrap();
///     assert_eq!(Percent::rescale(channel).raw(), 50);
///     assert_eq!(Percent::rescale(u64::MAX).raw(), 100);
/// }
/// ```
///
/// Proofs: for every integer, typekin decides at expansion, per operation,
/// right-hand side, and pointer width, whether the domain makes a check
/// impossible to fail, and drops it: validation of a closed result, and
/// the overflow or division-by-zero test the domain rules out. A proof
/// needs written evidence for the operation; each proof evaluates at most
/// 64 operand part pairs per width (8 parts of a same-type operand), merging
/// the nearest parts of larger domains into fewer, and
/// `with = max_proof_budget` raises that to 256 (16 parts). Domains of
/// intervals, holes, lenses, and multiples (`mul`, `rem_euclid`) qualify;
/// `<<`, `>>` and the bit operators also use the known bits of the domain.
/// `without = proven` turns proofs off. `prove = [..]` lists operations that
/// must be proven (and raises the work too) and fails expansion with a
/// counterexample otherwise.
/// Under `checked` nothing is proven.
///
/// The functions of a domain are opaque to typekin's proofs, but on a `u8` or `i8`
/// type whose validation runs in constants (the default or `nightly`,
/// without `refine`), rustc proves the operations `prove` lists: a hidden
/// constant that `cargo check` evaluates runs the validation on every result
/// of valid operands and fails the build with the first one it rejects
/// (`Small + Small not closed: result rejected by is_small: 1 + 100 = 101`).
/// Those operations then skip validation as proven ones do; each costs some
/// 30 ms of const evaluation, and the type's other operations still
/// validate.
///
/// ```
/// const fn is_even(value: u8) -> bool {
///     return value % 2 == 0;
/// }
///
/// #[typekin::integral(domain = self::is_even(_), prove = [add, mul, bitand(u8)])]
/// struct Even(u8);
///
/// fn main() {
///     let six = Even::try_make(6).unwrap();
///     assert_eq!((six + six).raw(), 12);
///     assert_eq!((six & 0b11).raw(), 2);
/// }
/// ```
///
/// `refine` narrows what a type accepts without changing what other types
/// see. `domain` stays the API domain: what `Within` targets and `typekin`
/// friends prove against, the bounds `into_*` conversions follow, what
/// `prove` checks, and what the "Cannot fail validation" doc lines promise.
/// `refine` is the accepted domain, which must lie in `domain` at every
/// pointer width (expansion fails with a counterexample otherwise): every
/// ingress and operation result validates against it, failure messages name
/// it (`Pct: value not in ..=63`), and proofs, `FIRST`, `next`, and storage
/// follow it. The functions of `domain` run beside both. The catch, the consumer's
/// decision: values `domain` admits but `refine` rejects are no longer
/// accepted (`try_make` returns `Err`, `of` panics, deserializing fails), and
/// because storage follows `refine`, narrowing it can change layout
/// (`size_of::<Option<T>>()` once `refine` excludes zero). Floats, `text`,
/// and `packed` reject `refine`; bitflag's `integral = [..]` takes it.
///
/// ```
/// #[typekin::integral(domain = ..=100, refine = ..=63)]
/// struct Pct(u8);
///
/// #[typekin::integral(domain = ..=100, friend = _(Pct) -> Within)]
/// struct Percent(u8);
///
/// fn main() {
///     assert_eq!(Pct::try_make(64).map(Pct::raw), Err(64));
///     // `|` stays inside `..=63`: proven, so not validated.
///     let low = Pct::try_make(42).unwrap() | Pct::try_make(21).unwrap();
///     assert_eq!(low.raw(), 63);
///     assert_eq!(Percent::of(low).raw(), 63);
/// }
/// ```
///
/// The functions of `refine` run only for the accepted domain, after those
/// of `domain`; without a set beside them, the set of `domain` stays. Other
/// types still see `domain` without them, so `Within` targets keep proving
/// the type, which a function in `domain` would prevent. As one in `domain`
/// does, they block proofs, `FIRST`, and the extremes, and failure messages
/// name them (`Prime: value not in ..=50 or rejected by is_prime`). The set
/// of `refine` may reach outside `domain` where its functions reject
/// every value there: `cargo check` evaluates a constant that calls them
/// on each such value (at most 65536 per pointer width, else expansion
/// fails) and fails with the first they accept
/// (`Prime: refine not within domain: value not in 2..=100 accepted by
/// is_odd: 1`). Those functions must then be `const fn` whatever `konst`
/// says; rustc reports a non-const one. A generic type evaluates the
/// constant where a constructor is instantiated, so `cargo build`, not
/// `cargo check`, reports it.
///
/// ```
/// const fn is_prime(raw: u8) -> bool {
///     let mut divisor = 2;
///     while divisor <= raw / divisor {
///         if raw % divisor == 0 {
///             return false;
///         }
///         divisor += 1;
///     }
///     return raw >= 2;
/// }
///
/// // `..=50` reaches outside `domain` at 0 and 1, which `is_prime` rejects.
/// #[typekin::integral(
///     domain = 2..=100,
///     refine = ..=50 & self::is_prime(_),
/// )]
/// struct Prime(u8);
///
/// // Proven against the published `2..=100`.
/// #[typekin::integral(domain = 2..=100, friend = _(Prime) -> Within)]
/// struct Factor(u8);
///
/// fn main() {
///     assert_eq!(Prime::try_make(4).map(Prime::raw), Err(4));
///     assert_eq!(Prime::try_make(53).map(Prime::raw), Err(53));
///     assert_eq!(Factor::of(Prime::try_make(7).unwrap()).raw(), 7);
/// }
/// ```
///
/// Storage: the private field is `NonZero` when the domain excludes zero
/// (`without = non_zero` keeps the primitive). Without a `storage` key, a
/// private validated field whose domain hull holds at most 256 values at every
/// pointer width, narrower than the raw type, is stored as a generated
/// `{Type}Storage` enum, so rustc knows the range; `size_of` is unchanged.
/// Under `unsafe_code = deny` that default is off. `storage` chooses instead:
///
/// - `storage = default`: the primitive, or `NonZero` for a domain without
///   zero; never an enum.
/// - `storage = enum`: the enum, also under `unsafe_code = deny`, up to
///   256 values.
/// - `storage = narrow`: the narrowest primitive of the same signedness that
///   holds the hull, which changes `size_of`; where the hull holds at most
///   256 values (not under `unsafe_code = deny`), an enum over that
///   primitive, so `Option<W>` keeps the size of `W` too.
/// - `storage = niche` and `storage = pattern` (below).
///
/// `raw()` always returns the declared primitive. `AsRef<raw>` exists on
/// primitive storage, and on `NonZero` storage unless
/// `unsafe_code = deny`; an explicit `with = as_ref` beside any other
/// storage, the default enum included, is an error: `storage = default`
/// keeps the primitive.
///
/// Two opt-in storages give `Option<W>` the size of `W` where the domain
/// leaves a value out; each needs a private field and generated field
/// access, and has no `AsRef<raw>`:
///
/// - `storage = niche`: a domain that admits 0 and excludes some value
///   at every pointer width (one without 0 is `NonZero` already) is stored
///   in `NonZero` with an excluded value moved onto 0: `!raw` when unsigned
///   `MAX` or signed `-1` is excluded, `raw ^ MIN` when signed `MIN` is,
///   else `raw.wrapping_sub(e)` for the excluded `e` past the hull or next
///   to a hole, per pointer width where that differs. Reads decode and
///   writes encode, one instruction each (comparisons are free under `!`
///   and `^ MIN`); `Option<Option<W>>` stays wider. Under `unsafe_code =
///   deny` writes test `NonZero::new`. Bitflag value types take it through
///   their nested `integral = [storage = niche]`.
/// - `storage = pattern`: the field is `core::pat::pattern_type!(raw is
///   lo..=hi)` over the domain's hull (one hull at every pointer width,
///   narrower than the raw type, any size), so rustc and LLVM know the range
///   with no decoding, and every value past the hull is a niche
///   (`Option<Option<W>>` keeps the size too). Pattern types are an incomplete
///   nightly feature: the crate declaring the type needs
///   `#![feature(pattern_types)]`, which typekin cannot enable, and the type
///   `with = nightly`. Writes and
///   reads `transmute` (U6): it needs `unsafe_code = allow`, writes after
///   validation test the hull only in debug builds, and bitflag value types
///   reject it. A pattern type implements no `PartialEq` and rustc cannot yet
///   derive `Clone` over one, so typekin writes `Clone` and `==` itself:
///   constants of the type do not match as patterns.
///
/// The catch of both: the stored bits are no longer the value. A
/// `#[repr(transparent)]` typekin type read through FFI, `transmute` or
/// `bytemuck` sees `!raw` (niche storage), and a stored 0 (niche) or a value
/// past the hull (pattern) is undefined behavior. `raw()`, traits, Serde
/// and `Within` all go through the decoded value.
///
/// ```
/// #[typekin::integral(domain = ..=4_000_000_000, storage = niche)]
/// struct Reading(u32);
///
/// fn main() {
///     let reading = Reading::try_make(7).unwrap();
///     assert_eq!(reading.raw(), 7);
///     assert_eq!(size_of::<Option<Reading>>(), size_of::<u32>());
/// }
/// ```
///
/// Each validated type documents its domain and storage. rustc's
/// `improper_ctypes` lints do not flag these types; pass the raw primitive
/// across FFI and build with `try_make`.
///
/// `unsafe_code`'s default comes from the declaring crate's lint level, as
/// Cargo passes it to rustc: its `[lints.rust] unsafe_code` (or, with
/// `[lints] workspace = true`, the workspace's `[workspace.lints.rust]`),
/// and lint flags in `RUSTFLAGS`. Any level other than `allow` makes
/// `unsafe_code = deny` the default for every typekin type in that crate;
/// `allow` or no level keeps `allow`. The per-type key overrides it. A
/// `#![forbid(unsafe_code)]` written in the crate root is invisible to the
/// macro, so such a crate uses the manifest table or the per-type key.
///
/// The environment variable `TYPEKIN_NO_UNSAFE=1`, set by whoever builds
/// (CI, a certification build, or a workspace's `.cargo/config.toml`
/// `[env]`), is a kill switch: every typekin type of every crate in that
/// build, dependencies included, expands as `unsafe_code = deny`, over the
/// per-type key and the manifest (precedence: the variable, key, manifest,
/// `allow`). Only unset and `1` are accepted; changing it rebuilds this
/// crate. A per-type `unsafe_code = allow` is overridden, not an error;
/// `storage = pattern` and an explicit `with = as_ref` on `NonZero` storage
/// stay errors, naming `TYPEKIN_NO_UNSAFE`. Narrow storage then loses its enum (`Option` may grow),
/// types stop vouching, and unchecked reads and arithmetic become checked.
///
/// Under `unsafe_code = allow`, integer generated code uses
/// `unsafe` where it rests on a validation that has run or a proof, telling
/// LLVM the domain (`assert_unchecked` on reads, `NonZero::new_unchecked`,
/// `unchecked_add` for proven operations, `transmute` into enum and pattern
/// storage), and to borrow the raw value out of `NonZero` storage (a
/// pointer cast). Each such fact is `debug_assert!`ed first, and typekin's
/// proofs are verified once in typekin's own tests. The catch: a value
/// outside its domain, which only user `unsafe` code (`transmute`, FFI)
/// can build, is undefined behavior at its first read or construction, not
/// merely an invalid value. It also vouches for the type's published domain
/// (its `IntKin` constant calls the `unsafe` `vouched()`), so `Within`,
/// `Rescale`, `typekin`, and packed targets trust it.
/// `unsafe_code = deny` restores fully safe output and leaves the type
/// unvouched, so those targets validate its values.
/// Generated `unsafe` is reported at the type's name, so a crate with
/// `#![forbid(unsafe_code)]` (or `deny`) rejects it there; the crate sets the
/// lint in its manifest or `unsafe_code = deny` on that type.
///
/// The functions forwarding to `core` come in groups, each with one flag.
/// Integers have `core_bits` (bit queries and operations, `BITS`),
/// `core_bytes` (byte order), and `core_math` (`abs`, `pow`, `div_euclid`,
/// `midpoint`, …), on by default, and the opt-in `core_wrapping`,
/// `core_saturating`, `core_overflowing`, and `core_strict` (`wrapping_*`,
/// …); the restricted overlays turn them all off. Floats have `core_float`
/// and `float_math`, and a `u8` the opt-in `core_ascii`. A caller who wants
/// their own `count_ones` writes `without = core_bits` and defines the
/// methods they need. The bit-access methods (`bit_access`; unsigned only)
/// read the raw value in parts: `byte{i}`, `word{i}`, `dword{i}`, and
/// `qword{i}`. `funnel_shl` and `funnel_shr` need `with = nightly`;
/// calling them in a constant also requires `konst = nightly`.
///
/// The item and its field take doc comments and lint attributes (`allow`,
/// `expect`, `warn`, `deny`, `forbid`). `#[derive]` of `Debug`, `PartialEq`,
/// `Eq`, `PartialOrd`, `Ord`, or `Hash` replaces typekin's own, so it needs
/// its flag off (`without = debug` beside `#[derive(Debug)]`). `Copy` and
/// `Clone` are always typekin's: generated code copies the value, and no
/// flag turns them off. Every other attribute, a `#[repr]` or another
/// macro's included, is an error: typekin
/// cannot see what it would make of the type, and a derived constructor
/// (`Deserialize`) would skip validation. rustc hands typekin every
/// attribute below its own, so the check sees them all.
///
/// `#[derive(Default)]` written below the attribute is consumed: typekin
/// generates `Default` itself as the primitive's default (`0`), built without
/// a runtime check and without bounds on generic parameters. It is accepted
/// when the domain admits zero at every pointer width and calls no function;
/// otherwise it is an error. With functions, opt in with
/// `with = default_or_panic` (instead of the derive): `Default` validates
/// zero at runtime and **panics** when validation rejects it. Without
/// functions, or under `checked`, the flag is an error. Both are
/// a `const impl` under `konst = nightly`, like the
/// other trait impls; the caller then needs
/// `#![feature(const_trait_impl, const_default)]`.
///
/// ```
/// #[typekin::integral(domain = ..=9)]
/// #[derive(Default)]
/// struct Digit(u8);
///
/// const fn is_small(raw: u8) -> bool {
///     return raw < 10;
/// }
///
/// #[typekin::integral(domain = self::is_small(_), with = default_or_panic)]
/// struct Small(u8);
///
/// fn main() {
///     assert_eq!(Digit::default().raw(), 0);
///     assert_eq!(Small::default().raw(), 0);
/// }
/// ```
///
/// Signed integers implement `Neg` following the overlay's arithmetic;
/// unsigned ones have none. Integers convert to `f32`/`f64` with `into_*`
/// where every value is exact and with checked `try_into_*` otherwise.
/// `Neg` and `abs` skip validation when the domain makes their result valid
/// (`domain = -10..=10`).
///
/// Pointer-sized conversions and implicit friends follow the consumer target's
/// pointer width, including when cross-compiling:
///
/// ```
/// #[typekin::integral(konst = none)]
/// struct Wide(u64);
///
/// let value = Wide::make(1u64 << 32);
/// #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
/// assert_eq!(value.try_into_usize(), Err(()));
/// #[cfg(target_pointer_width = "64")]
/// assert_eq!(value.into_usize(), (1u64 << 32) as usize);
/// ```
///
/// A friend must grant a capability: an empty list (`-> []`) is an error.
/// A conversion callback must be a `fn(Source) -> Primitive`, and const
/// friendship also requires a const callback.
///
/// Incorrect input and output types are rejected:
///
/// ```compile_fail
/// struct Source;
/// fn convert(_: u16) -> u32 { 0 }
/// #[typekin::integral(konst = none, friend = convert(Source) -> Make)]
/// struct Value(u32);
/// # fn main() {}
/// ```
///
/// ```compile_fail
/// struct Source;
/// fn convert(_: Source) -> u16 { 0 }
/// #[typekin::integral(konst = none, friend = convert(Source) -> Make)]
/// struct Value(u32);
/// # fn main() {}
/// ```
///
/// Const friendship (`konst = nightly`) also rejects a non-const callback:
///
/// ```compile_fail
/// #![feature(const_clone, const_cmp, const_convert, const_destruct)]
/// #![feature(const_ops, const_trait_impl, const_unsigned_bigint_helpers, derive_const)]
/// struct Source;
/// fn convert(_: Source) -> u32 { 0 }
/// #[typekin::integral(
///     konst = nightly,
///     friend = convert(Source) -> Make,
/// )]
/// struct Value(u32);
/// # fn main() {}
/// ```
#[proc_macro_attribute]
pub fn integral(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand_hideable(
        attr,
        item,
        syn::parse2::<integral::cfg::Cfg>,
        |attr, item: ItemStruct| integral::maker::ekran(Box::new(attr), item),
    );
}

/// Generates a transparent `f32`/`f64` newtype and its configured API.
///
/// # Inputs
///
/// - **Required item:** a tuple struct with exactly one `f32` or `f64` field.
///   Generic float structs require that value field to be private.
/// - Every configuration argument of [`integral`], all optional, plus `math`.
///
/// Floats share the integral configuration. Differences:
///
/// - `overlay` takes only `int`, `point`, and `checked`.
/// - `prove` is rejected, and so are the integer-only flags (`proven`,
///   `non_zero`, the integer `core_*` groups, `core_ascii`, `bit_access`,
///   the bitwise operators, binary/octal/hex formatting), and `storage`
///   other than `default`.
/// - `domain` uses float constants (`0.0..=1.0 & !{0.5} & is_finite`).
///   Ranges, rosters, and multiples reject NaN; their complements (`!{0.5}`)
///   admit it. Values keep the sign of zero: `-0.0 == 0.0`, but
///   `1.0 / -0.0` is negative infinity, and a domain may admit one zero
///   alone. `Eq`, `Ord`, and `Hash` need a domain that rejects NaN and
///   admits at most one zero, and a private value field. Other types have
///   none of them, and asking for them is an error. Use
///   [`normalized_float`] to reject NaN and store `-0.0` as `+0.0`, or
///   [`total_float`] to order all bit patterns, including NaNs.
/// - `math = core | std` selects where `floor`, `sqrt`, … come from in
///   domains and the `float_math` API: `std` uses inherent methods.
///   `with = nightly` instead uses `core::fNN::math` (no_std,
///   `#![feature(core_float_math)]`) and turns on `float_math`; `math` beside
///   it is an error.
/// - `Math` friends grant `Make` and arithmetic only; `Bit` is rejected.
///   `_(Source) -> Within` takes a float source of the same primitive kind,
///   an `f32` source into an `f64` target, or an integer source whose every
///   value is exactly representable in the target (|v| ≤ 2^24 for `f32`,
///   2^53 for `f64`, or larger multiples of a sufficient power of two),
///   whose every number (NaN and each zero included) the target admits; a
///   refutation names the first inexact value. `typekin` friends from those
///   sources skip what the source's `FloatDomain` implies. Typekin computes
///   a float only where the conversion is exact: an `f64` source into `f32`
///   is an error, floats take no `Rescale`, and an integer target rejects a
///   float `Within` source. `unsafe_code` decides only whether the type
///   vouches for its published domain (and U8), as for `text` and `packed`.
/// - Floats add `Neg`, `LowerExp`/`UpperExp`, `Sum`/`Product` (one validation
///   per call), `core_float` methods, and exact float-to-integer `try_into_*`.
/// - `without = core_float` and `without = float_math` remove those groups,
///   as `without = core_bits` and the other groups do for integers.
/// - `#[derive(Default)]` and `with = default_or_panic` build `+0.0`, as
///   integers build `0`.
/// - The domain's extremes (`<W as typekin::proof::FloatKin>::DOMAIN`'s
///   `min()` and `max()`) are the smallest and the largest valid number: the
///   value next to an exclusive bound (`0.0..1.0` has
///   `max() == Some(1.0_f64.next_down())`), an infinity at an unbounded end
///   and without a domain, `+0.0` where both zeros are valid, never NaN.
///   Domains with a function lens or `mul`, and `is_nan` alone, have none.
/// - `make_clamped` clamps into a domain that is one interval of numbers,
///   NaN excluded (`0.0..1.0` clamps `1.0` to `max()`), and **panics** on NaN,
///   which has no nearest value, with the message `of` gives; under
///   `checked` it is left out. There is no `from_f64_clamped`.
///
/// ```
/// #[typekin::float(domain = 0.0..=1.0)]
/// struct Unit(f64);
///
/// assert_eq!(Unit::make_clamped(-3.0).raw(), 0.0);
/// assert_eq!(Unit::make_clamped(f64::INFINITY).raw(), 1.0);
/// ```
///
/// ```
/// #[typekin::float(konst = none)]
/// struct Meters(f64);
///
/// let width = Meters::make(2.5);
/// assert_eq!((-width * 2.0).raw(), -5.0);
/// assert_eq!(Meters::make(f64::NAN).partial_cmp(&width), None);
/// ```
///
/// A domain without NaN and with at most one zero is totally ordered:
///
/// ```
/// #[typekin::float(konst = none, domain = 1.0..=10.0)]
/// struct Gain(f64);
///
/// assert!(Gain::try_make(f64::NAN).is_err());
/// let low = Gain::try_make(1.5).unwrap();
/// let high = Gain::try_make(8.0).unwrap();
/// assert_eq!(low.max(high), high);
/// ```
///
/// Both zeros compare equal, yet keep their sign:
///
/// ```
/// #[typekin::float(konst = none, domain = 0.0..=1.0)]
/// struct Unit(f64);
///
/// let negative = Unit::try_make(-0.0).unwrap();
/// assert_eq!(negative, Unit::try_make(0.0).unwrap());
/// assert_eq!(negative.raw().recip(), f64::NEG_INFINITY);
/// ```
///
/// Conversions to integers are checked; `as` would round or saturate:
///
/// ```
/// #[typekin::float(konst = none)]
/// struct Meters(f64);
///
/// assert_eq!(Meters::make(4.0).try_into_u8(), Ok(4));
/// assert_eq!(Meters::make(4.5).try_into_u8(), Err(()));
/// assert_eq!(Meters::make(256.0).try_into_u8(), Err(()));
/// assert_eq!(Meters::make(f64::NAN).try_into_i64(), Err(()));
/// ```
///
/// `Ord` needs a private value field: a public one could store NaN.
///
/// ```compile_fail
/// #[typekin::float(konst = none, domain = 1.0..=10.0, with = ord)]
/// pub struct Exposed(pub f64);
/// # fn main() {}
/// ```
#[proc_macro_attribute]
pub fn float(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand_float(attr, item, integral::cfg::Cfg::parse_float);
}

/// Generates an `f32` or `f64` newtype ordered by the primitive's
/// `total_cmp`. Takes the same item and configuration as [`float`], with
/// these differences:
///
/// - `Eq`, `Ord`, and `Hash` default on even with NaNs or a public field.
///   Equality and hashing use `to_bits()`: negative zero sorts before
///   positive zero, and NaNs compare equal exactly when their bits match.
///   `PartialOrd` always returns `Some`, even with `without = ord`.
/// - Raw floats cannot be `Rel` friends in either direction: primitive
///   equality merges the zeros. Wrap both operands for total comparison,
///   or compare their raw values for primitive semantics. Other `Rel`
///   conversions must preserve the friend's equality and order.
/// - Domains and arithmetic retain [`float`] semantics. Arithmetic need
///   not preserve NaN payloads.
///
/// ```
/// #[typekin::total_float]
/// struct Key(f64);
///
/// assert!(Key::make(-0.0) < Key::make(0.0));
/// let nan = Key::make(f64::from_bits(0x7ff8_0000_0000_0001));
/// assert_eq!(nan, nan);
/// assert!(nan > Key::make(f64::INFINITY));
/// ```
#[proc_macro_attribute]
pub fn total_float(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand_float(attr, item, integral::cfg::Cfg::parse_total_float);
}

/// Generates an `f32` or `f64` newtype that rejects NaN and stores `-0.0`
/// as `+0.0`. Takes the same item and configuration as [`float`], with
/// these differences:
///
/// - Validation rejects NaN whatever the domain: `domain = D` validates
///   `(D) & !is_nan` where `D` admits a NaN, and a type without a domain
///   validates `!is_nan`. `try_make` therefore always reports failure.
/// - Every write stores `-0.0` as `+0.0`, results that skip validation
///   included, so equal values have equal bits. The domain must admit
///   both zeros or neither.
/// - `Eq`, `Ord`, and `Hash` default on; hashing uses `to_bits()`. As for
///   [`float`], they need a private value field.
///
/// ```
/// #[typekin::normalized_float(domain = 0.0..=1.0)]
/// struct Unit(f64);
///
/// let zero = Unit::try_make(-0.0).unwrap();
/// assert!(zero.raw().is_sign_positive());
/// assert!(Unit::try_make(f64::NAN).is_err());
/// let half = Unit::try_make(0.5).unwrap();
/// assert_eq!(half.max(zero), half);
/// ```
///
/// A domain that admits one zero alone is an error:
///
/// ```compile_fail
/// #[typekin::normalized_float(domain = is_sign_positive)]
/// struct Positive(f64);
/// # fn main() {}
/// ```
#[proc_macro_attribute]
pub fn normalized_float(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand_float(
        attr,
        item,
        integral::cfg::Cfg::parse_normalized_float,
    );
}

fn expand_float(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
    parse: fn(syn::parse::ParseStream) -> syn::Result<integral::cfg::Cfg>,
) -> proc_macro::TokenStream {
    return expand_hideable(
        attr,
        item,
        |attr| parse.parse2(attr),
        |attr, item: ItemStruct| integral::maker::ekran(Box::new(attr), item),
    );
}

/// Generates an integral newtype with the fixed `circular` overlay.
///
/// Equivalent to `#[typekin::integral(overlay = circular, ...)]`: it takes the
/// item and every configuration argument of [`integral`] except `overlay`.
#[proc_macro_attribute]
pub fn circular(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return overlaid_integral(OverlayKind::Circular, attr, item);
}

/// Generates an integral newtype with the fixed `delta` overlay.
///
/// Equivalent to `#[typekin::integral(overlay = delta, ...)]`: it takes the
/// item and every configuration argument of [`integral`] except `overlay`.
#[proc_macro_attribute]
pub fn delta(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return overlaid_integral(OverlayKind::Delta, attr, item);
}

/// Generates an integral newtype with the fixed `sequential` overlay.
///
/// Equivalent to `#[typekin::integral(overlay = sequential, ...)]`: it takes
/// the item and every configuration argument of [`integral`] except `overlay`.
#[proc_macro_attribute]
pub fn sequential(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return overlaid_integral(OverlayKind::Sequential, attr, item);
}

/// Generates an integral newtype with the fixed `wrapping` overlay.
///
/// Equivalent to `#[typekin::integral(overlay = wrapping, ...)]`: it takes the
/// item and every configuration argument of [`integral`] except `overlay`.
#[proc_macro_attribute]
pub fn wrapping(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return overlaid_integral(OverlayKind::Wrapping, attr, item);
}

/// Generates an integral or float newtype with the fixed `point` overlay.
///
/// Equivalent to `#[typekin::integral(overlay = point, ...)]`, or on an
/// `f32`/`f64` field to `#[typekin::float(overlay = point, ...)]`: it takes
/// the item and every configuration argument of [`integral`] (of [`float`] for
/// a float field) except `overlay`.
///
/// Float points also omit `Neg`, `Sum`, `Product`, and the
/// `core_float`/`float_math` methods.
#[proc_macro_attribute]
pub fn point(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return overlaid_integral(OverlayKind::Point, attr, item);
}

/// Generates an integral newtype with the fixed `nominal` overlay: a value
/// that is only told apart from others, such as an identifier, a port, or a
/// header field.
///
/// Equivalent to `#[typekin::integral(overlay = nominal, ...)]`: it takes the
/// item and every configuration argument of [`integral`] except `overlay`.
///
/// A nominal value keeps construction, `raw()`, `Eq`, `Hash`, `Debug`, `Copy`,
/// and `Clone`, and drops every operator, linear ordering, conversion, radix
/// formatting, `AsRef`, `FromStr`, `map`, the clamping constructors, and
/// the extremes of its published domain.
/// Like `point` it selects no arithmetic.
///
/// ```
/// #[typekin::nominal(with = display)]
/// struct Port(u16);
///
/// let http = Port::make(80);
/// assert_eq!(http, Port::make(80));
/// assert_eq!(http.raw(), 80);
/// assert_eq!(http.to_string(), "80");
/// ```
#[proc_macro_attribute]
pub fn nominal(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return overlaid_integral(OverlayKind::Nominal, attr, item);
}

/// Generates an integral newtype with the fixed `counter` overlay: a value
/// that only ever steps by one, such as an identifier, a generation, or a
/// revision.
///
/// Equivalent to `#[typekin::integral(overlay = counter, ...)]`: it takes the
/// item and every configuration argument of [`integral`] except `overlay`.
///
/// A counter keeps linear ordering and adds `FIRST`, the lowest valid value,
/// `next()`, `saturating_next()`, and `checked_next()`. It drops every
/// operator, comparison with the primitive, and the `core_*` methods, like
/// `sequential` without `+`, `-`, and `Neg`. `next()` is `self + 1` with
/// checked arithmetic: past the maximum or the domain it panics, and under
/// `checked` it returns `Result<Self, Option<Raw>>` as the
/// operators do. `saturating_next()` returns `self` where `next()` would fail,
/// and `checked_next()` returns `None` there, with or without `checked`;
/// it never panics.
///
/// `FIRST` is found at expansion, so functions in the domain are an error.
///
/// ```
/// #[typekin::counter(domain = 1..)]
/// struct Revision(u64);
///
/// let first = Revision::FIRST;
/// let last = Revision::try_make(u64::MAX).unwrap();
/// assert_eq!(first.raw(), 1);
/// assert!(first < first.next());
/// assert_eq!(last.saturating_next(), last);
/// assert_eq!(last.checked_next(), None);
/// ```
#[proc_macro_attribute]
pub fn counter(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return overlaid_integral(OverlayKind::Counter, attr, item);
}

/// Generates an integral newtype with the fixed `limit` overlay: a bound that
/// other values are checked against, such as a capacity, a maximum length, or
/// a retry budget.
///
/// Equivalent to `#[typekin::integral(overlay = limit, ...)]`: it takes the
/// item and every configuration argument of [`integral`] except `overlay`.
///
/// A limit keeps linear ordering, comparison with its primitive on the right
/// (`limit < len`; `with = primitive_left` adds `len > limit`), and the
/// lossless conversions (`into_*`, `From`). It drops every operator, so no
/// `limit * 2` can leave the domain at run time, and `Neg`, the `core_*`
/// methods, and the fallible conversions (`try_into_*`, `TryFrom`;
/// `with = try_into` restores them). Like `point` it has no say about
/// arithmetic or ordering.
///
/// ```
/// #[typekin::limit(domain = 1..=65535)]
/// struct PayloadLimit(usize);
///
/// let limit = PayloadLimit::try_make(1024).unwrap();
/// let len = 2048usize;
/// assert!(limit < len);
/// assert!(limit == 1024usize);
/// assert_eq!(limit.into_u64(), 1024);
/// ```
#[proc_macro_attribute]
pub fn limit(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return overlaid_integral(OverlayKind::Limit, attr, item);
}

/// Generates an integral newtype with the fixed `saturating` overlay: a
/// quantity whose arithmetic stops at the ends of its domain, such as a
/// volume, a brightness, or a health bar.
///
/// Equivalent to `#[typekin::integral(overlay = saturating, ...)]`: it takes
/// the item and every configuration argument of [`integral`] except
/// `overlay`.
///
/// `+`, `-`, `*`, `/`, their assignments, and signed `Neg` saturate at the
/// bounds of the accepted domain (`refine` where given), not the primitive's:
/// the primitive's `saturating_*` result clamped into the domain, which is
/// the exact result clamped. No result fails validation, with or without
/// `checked`, so only division by zero can fail, as division does; a domain
/// without zero leaves no check. The domain must be one interval at every
/// pointer width, without functions. `%` and the bitwise operators
/// have no saturating form: requesting one is an error. The `checked_*`
/// forms keep `core`'s meaning: `None` on overflow or an invalid result.
///
/// ```
/// use typekin::prelude::*;
///
/// #[typekin::saturating(domain = 1..=100)]
/// struct Volume(u8);
///
/// let loud = Volume::try_make(90).unwrap();
/// let quiet = Volume::try_make(5).unwrap();
/// let step = Volume::try_make(20).unwrap();
/// assert_eq!(Some(loud + step), Volume::DOMAIN.max());
/// assert_eq!(Some(quiet - Volume::try_make(10).unwrap()), Volume::DOMAIN.min());
/// assert_eq!((quiet + step).raw(), 25);
/// assert_eq!(loud.checked_add(step), None);
/// ```
#[proc_macro_attribute]
pub fn saturating(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return overlaid_integral(OverlayKind::Saturating, attr, item);
}

/// Generates a sealed hierarchy of marker traits and zero-sized leaf structs.
///
/// # Inputs
///
/// - **Required item:** a non-generic, safe, empty trait without supertraits.
///   It is the root seal.
/// - **Required attribute:** one or more marker nodes.
/// - **Optional attributes:** `without = FLAG | [FLAG, ...]` and
///   `with = human_readable`, anywhere among the nodes. The seal and
///   node names are always the caller's.
///
/// A node is `[visibility] Name` for a leaf or `[visibility] Name { ENTRY, ...
/// }` for a branch, where an entry is a child node or an associated type.
/// Omitted visibility inherits from its parent; top-level nodes inherit the
/// root seal's visibility. Branches extend their parent and the tree seal,
/// while leaves implement every ancestor trait. Names must be unique within
/// the tree, and every branch needs at least one child. Nodes accept doc
/// comments and no other attributes.
///
/// Leaves derive `Clone`, `Copy`, `Debug`, `Default`, `PartialEq`, `Eq`,
/// `Hash`, `PartialOrd`, and `Ord`, and top-level branches require them, so
/// code generic over any branch can copy, compare, or print its markers, and
/// derives on types generic over them need no extra bounds. `without` removes
/// any of them: `clone`, `copy`, `debug`, `default`, `partial_eq`, `eq`,
/// `hash`, `partial_ord`, `ord`. A trait another one needs must be removed with
/// it (`copy` needs `clone`). These supertraits make branches
/// non-`dyn`-compatible; removing all but `debug` restores it.
///
/// # Associated types
///
/// A branch declares `type Name` or `type Name: BOUNDS` among its children.
/// A leaf binds every type its ancestors declare, impl-style:
/// `Name { type Kind = Other; }`. A type leaves bind that no ancestor declares
/// is declared on their parent branch, bounded by the deepest node above every
/// leaf it is bound to (`Self` is the binding leaf), or unbounded when a bound
/// type is not a leaf of the tree. A name is declared once along a path.
///
/// `type Rev = A <-> B`, or `type Rev = [A <-> B, C <-> C, ...]`, in a branch
/// is shorthand for `type Rev: Branch<Rev = Self>` and the leaves
/// `A { type Rev = B; }` and `B { type Rev = A; }`; `C <-> C` declares one
/// leaf bound to itself. The bound makes `Rev` an involution: generic code
/// sees `<D::Rev as Branch>::Rev` as `D`. Pair members take a visibility and
/// doc comments; their leaves bind only `Rev`.
///
/// ```text
/// #[typekin::tree(
///     without = [hash, partial_ord, ord],
///     /// Which way traffic flows.
///     pub Direction {
///         /// The opposite direction.
///         type Rev = pub In <-> pub Out,
///     },
/// )]
/// trait MakerSeal {}
/// ```
///
/// Keep the root trait private to seal public branches. The macro allows public
/// branches with private root bounds and suppresses the corresponding lint.
#[proc_macro_attribute]
pub fn tree(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand::<marker_tree::Cfg, ItemTrait>(
        attr,
        item,
        marker_tree::expand,
    );
}

/// Generates a unit-variant bitflag enum and its `{Enum}Value` type.
///
/// # Inputs
///
/// - **Required item:** a non-generic enum with at least one variant, all of
///   them unit variants.
/// - **Item attributes:** doc comments and lint attributes on the enum and
///   its variants; the enum may also derive `Debug` or `Hash` beside
///   `without = debug` or `hash`. It always derives `Clone` and `Copy`. Any
///   other attribute is an error, as in [`integral`].
/// - **Required argument:** `repr = TYPE`, the enum's numeric
///   representation; typekin writes the enum's `#[repr(TYPE)]`, so the enum
///   carries no `#[repr(..)]` of its own.
/// - All other configuration arguments are optional.
///
/// # Configuration
///
/// - `konst = none | stable_1_97 | nightly`, as in [`integral`], also
///   applies to the value type. Even under `none`, functions in the nested
///   `domain` must be `const fn` to validate the named flag constants.
/// - `value_name = Ident` (default `{Enum}Value`)
/// - `serde = auto | name | value`: `Serialize` and `Deserialize` for the
///   enum and the value type, as names, hexadecimal unknown bits included,
///   for human-readable formats and the raw value otherwise (`auto`), always
///   names (`name`), or always the raw value (`value`)
/// - `friend = SPEC | [SPEC, ...]`
/// - `with = FLAG | [FLAG, ...]` and `without = FLAG | [FLAG, ...]`: `hash`,
///   `debug`, `make_value`, and `external` (on by default), `display`, and
///   `human_readable` (off by default). Set `human_readable` on the root
///   for both the enum and the value type.
/// - `integral = [INTEGRAL_CONFIGURATION]`
/// - `tree = NODE | [NODE | without = FLAGS, ...]`
/// - `unsafe_code = allow | deny`, `noun = "words"`, and `message = "words"`
///   (root only; forwarded to the value type, whose failure messages they
///   word as in [`integral`])
///
/// `SPEC` uses the friend conversion grammar. The bracketed `integral`
/// configuration accepts default-overlay integral validation (`refine`
/// included), friend, flag, and accessor settings; it rejects `overlay`,
/// `produce`, `tree`, and nonzero storage: the value type has no `Neg`,
/// since the complement of a set of flags is `!`, no `+`, `-`, `*`, `/`, or
/// `%` (nor their assignments), no conversions to `f32` or `f64`, and of
/// the `core_*` groups only `core_bits` (the others, `core_ascii`
/// included, are errors in `integral = [..]`); its shifts stay. Its
/// `storage` is `default` unless `storage = enum` or `storage = niche` asks
/// otherwise; `narrow` and `pattern` are errors. Its `error = Name` names
/// the value type's error enum, and the value type's `FromStr` fails with
/// `{Value}ParseError`; the enum's `FromStr` keeps `()`.
/// A value type is always `Clone` and `Copy`; its nested `with` and
/// `without` lists cannot name `clone` or `copy`.
/// Pointer-sized conversions follow the target width, as with [`integral`].
/// The value type, its errors, and its parse error take the enum's
/// visibility. The variants' constants share the value type's namespace:
/// a variant named like a constant it gets (`BITS` with `core_bits`) is an
/// error, and with validation `cargo check` rejects a variant the nested
/// validation excludes.
#[proc_macro_attribute]
pub fn bitflag(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand_hideable(
        attr,
        item,
        syn::parse2::<bitflag::cfg::Cfg>,
        |attr, item: ItemEnum| bitflag::maker::ekran(Box::new(attr), item),
    );
}

/// Generates a packed record: a transparent unsigned integer whose fields
/// are typed bit windows.
///
/// # Inputs
///
/// - **Required item:** a non-generic struct with named fields, each with
///   exactly one `#[bits(LO..HI)]`, `#[bits(LO..=HI)]`, or `#[bit(N)]`. Bit 0
///   is the least significant. Doc comments are the only other field
///   attributes.
/// - **Item attributes:** doc comments and lint attributes on the record,
///   which may also derive `Debug`, `PartialEq` and `Eq`, `Hash`, or
///   `PartialOrd` and `Ord` where `debug`, `eq`, `hash`, or `ord` is off. Any
///   other attribute is an error, as in [`integral`].
/// - **Required argument:** `repr = u8 | u16 | u32 | u64 | u128`.
/// - All other configuration arguments are optional.
///
/// # Configuration
///
/// - `konst = none | stable_1_97 | nightly`, as in [`integral`]. `none`
///   allows runtime field validation but does not disable field fit proofs.
/// - `value_name = Ident` (default `{Type}Values`)
/// - `error = () | Name`: `Name` replaces the raw value in `try_make`'s error
///   with a generated enum, as in [`integral`]
/// - `noun = "words"` and `message = "words"`: the failure messages' words,
///   as in [`integral`]
/// - `unsafe_code = allow | deny` (default from the crate's manifest, as in [`integral`]): whether the record
///   vouches for its published domain, its `IntKin` constant's one
///   `unsafe`; `deny` lets an `unsafe_code`-forbidding crate declare it
/// - `with = FLAG | [FLAG, ...]` and `without = FLAG | [FLAG, ...]`: `debug`,
///   `eq`, `hash`, `values_struct`, and `external` (on by default), `non_zero`,
///   `ord`, `serde`, and `human_readable` (off by default)
///
/// A field is `bool` (one bit), a fixed-width primitive integer (exactly its
/// width), or a typekin integer type (an integer-backed type, a bitflag value
/// type, or another packed record) whose every value fits its window, which
/// rustc proves at compile time. Windows may not overlap; unclaimed bits are
/// always zero.
///
/// The record gets `make` from the generated values struct, `fields` back
/// to it, a getter and a `with_{field}` setter per field, and the integral
/// core: `raw`, `try_make`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, and
/// optionally `Ord` and Serde. `make` and the setters never validate fields
/// whose type vouches for its domain (`DOMAIN.is_vouched()`); an
/// unvouched field is masked to its window and the record validated,
/// panicking on failure. Raw ingress (`try_make`, deserialization) checks
/// every field and the unclaimed bits. `with = non_zero` selects `NonZero`
/// storage once rustc proves that some vouched field excludes zero.
#[proc_macro_attribute]
pub fn packed(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand_hideable(
        attr,
        item,
        syn::parse2::<packed::Cfg>,
        |attr, item: packed::PackedItem| packed::ekran(Box::new(attr), item),
    );
}

/// Generates a validated text newtype over a `String`, a `Box<str>`, an
/// `Arc<str>`, or a `&'static str`.
///
/// # Warning: `text` is not a replacement for an enum
///
/// Always prefer an enum for a known set of values, unless there is a very
/// strong, valid, and verified reason not to. `domain = {"draft", "final"}`
/// accepts a closed set of strings, but the type still stores a heap-allocated
/// `String`. It is not `Copy`, matches compare strings, and a typo in a match
/// arm compiles. An enum names each value in the type system, matches
/// exhaustively, and costs no allocation; Serde can still read and write it
/// as a string. Use `text` for open-ended strings checked by rules,
/// not as a stringly-typed enum.
///
/// # Inputs
///
/// - **Required item:** a non-generic tuple struct with exactly one field of
///   one of the owners below, written unqualified: `String`, `Box<str>`,
///   `Arc<str>` (in scope from `std::sync` or `alloc::sync`), or
///   `&'static str`.
/// - **Item attributes:** as in [`integral`]; the item may derive `Clone`
///   (a `&'static str` text also `Copy`), `Debug`, or `Hash` beside
///   `without = clone`, `debug`, or `hash`. The comparisons and the
///   `#[repr]` are always typekin's.
/// - All configuration arguments are optional.
///
/// # Owners
///
/// The field type decides what the text holds and what it can do. Every
/// owner validates the same way and has `try_make(owner)`, `into_inner`,
/// `raw` (`&str`, or a `&'static str` text's `&'static str`), `as_str`,
/// `as_bytes`, `len`, `is_empty`, `Deref<Target = str>`, `AsRef<str>`,
/// `Borrow<str>`, `Display`, `Debug`, `Eq`, `Ord`, `PartialEq<str>` and
/// `PartialEq<&str>` (`name == "abc"`), `Hash`, `Clone`, Serde's
/// `Serialize`, friends, and the literal macro.
///
/// - `String`: everything else below, including `capacity`, `into_bytes`,
///   `map`, `+`, and the checked edits (`try_push` … `try_pop`).
/// - `Box<str>` and `Arc<str>`: `try_from_str`, `FromStr`, `TryFrom<&str>`
///   and `TryFrom<String>` (with `FromStr`'s error where the text validates;
///   an unvalidated text has `From` instead), `Deserialize` (validated before
///   the owner is built, without Serde's `rc` feature), and a non-`const`
///   `Default`; no edits, no `capacity`, no `EMPTY`. An `Arc<str>` clone
///   shares the allocation, and its reads are not `const`.
/// - `&'static str`: `Copy`, `EMPTY`, and `try_make` `const` by default
///   (`konst = stable_1_97`), so the literal macro
///   yields a constant; no `FromStr`, `try_from_str`, `TryFrom<&str>`,
///   `TryFrom<String>`, or `Deserialize` (the
///   input does not live for `'static`): `with = serde` generates
///   `Serialize` only.
///
/// What an owner cannot have is off by default; asking for it (`with =
/// from_str`) is an error, and `konst` makes `const` only what the owner
/// can. At `stable_1_97`, unvalidated `try_make` can move any owner. A
/// validated owned text may have to drop a rejected value, so construction
/// is not const on stable even when a literal is checked at compile time.
/// Where `try_make` is const, functions in the `domain` must be `const fn` and
/// `parsed` is an error. Use `konst = none` for runtime validation. A `typekin`
/// friend converts the source's value to the target's owner: moved for the
/// same owner, else copied or converted by `From`; a `&'static str` target
/// of an owned source fails to compile.
///
/// For these conversions a text publishes its domain as
/// `<T as typekin::proof::TextKin>::DOMAIN`, a `TextDomain<T>`: `owner()`
/// is `String`, `Box<str>`, `Arc<str>`, or `&'static str`; `values()` gives
/// the literal domain, if any; `length()` gives inclusive byte-length bounds
/// and `chars()` sorted inclusive code-point ranges. A visible field
/// publishes no literals and permits every length and character.
///
/// ```
/// use std::sync::Arc;
///
/// #[typekin::text(domain = {"draft", "final"})]
/// struct Stage(&'static str);
///
/// const DRAFT: Stage = stage!("draft");
///
/// #[typekin::text(len = 1..=64, friend = typekin _(Stage) -> Make)]
/// struct Label(Box<str>);
///
/// #[typekin::text(len = 1..=64)]
/// struct Shared(Arc<str>);
///
/// fn main() {
///     let copy = DRAFT;
///     assert_eq!((DRAFT.as_str(), copy.len()), ("draft", 5));
///     assert_eq!(Label::of(DRAFT).as_str(), "draft");
///     let shared: Shared = "a".parse().unwrap();
///     assert_eq!(shared.clone().into_inner(), shared.into_inner());
/// }
/// ```
///
/// # Configuration
///
/// - `std = bool` and `konst = none | stable_1_97 | nightly`, as in
///   [`integral`]. `none` also turns off the literal macro.
/// - `domain = {"literal", ...}`, or your own functions joined by `&`:
///   `domain = self::is_slug(_) & self::is_free(_)`
/// - `len = RANGE`, `chars = MEMBERS`, `forbid = MEMBERS`,
///   `allow = MEMBERS`, and `case = lower | upper`: declarative constraints
/// - `parsed = Type`: the text parses as `Type` by `FromStr`
/// - `error = () | Name`
/// - `noun = "words"` and `message = "words"`: the failure messages' words,
///   as in [`integral`]
/// - `friend = SPEC | [SPEC, ...]`
/// - `unsafe_code = allow | deny` (default from the crate's manifest, as in [`integral`]): only whether the type
///   vouches for the domain it publishes to `typekin` friends, its
///   `TextKin` constant's one `unsafe`; text generates no other `unsafe`.
///   Under `deny` (as a `#![forbid(unsafe_code)]` crate needs) it does not,
///   and `typekin` friends of it validate its values
/// - `with = FLAG | [FLAG, ...]` and `without = FLAG | [FLAG, ...]`
///   (`human_readable` as in [`integral`])
/// - `tree = NODE | [NODE | without = FLAGS, ...]`
/// - `lit_name = IDENT` and `lit_path = crate::PATH::Type` for the literal
///   macro (below)
///
/// A `domain` of literals lists every value, so it excludes functions, the
/// declarative constraints, and `parsed`.
/// Text friends accept `Make` only; `Make` needs a conversion callback or
/// the `typekin` marker. `of` panics on a rejected friend value and
/// `try_of` returns `try_make`'s error. Text compares with itself and
/// with `str` and `&str` on its right, so a `Rel` friend is an error. Set
/// `std = false` for an `alloc`-backed
/// generated API. `error = Name` generates the zero-sized `Name`, with a
/// message naming the type and its validation, in place of `()` in every
/// fallible result; the rejected candidate is still dropped. A failure
/// message writes a `domain`'s members in `str`'s `Debug` form
/// (`Proto: value not in {"tcp", "udp"}`), and the Serde rejection appends
/// the rejected string.
///
/// # Declarative constraints
///
/// - `len = 3..=30`: the byte length, one range of the integral domain
///   grammar (`1..`, `..=4096`, `2..8`); a range admitting no length or
///   every length is an error.
/// - `chars = [..]`: the only characters allowed. `forbid = [..]`: characters
///   never allowed, except those `allow = [..]` lists (`allow` needs
///   `forbid`). A member is a `char` literal or a class named after a
///   `char::is_ascii_*` method without `is_` (`ascii_alphanumeric`,
///   `ascii_digit`, `ascii_graphic`, `ascii_control`, …) or `ascii`; one
///   member or a bracketed list.
/// - `case = lower` rejects ASCII upper-case letters, `case = upper` ASCII
///   lower-case ones; other letters pass.
///
/// Every key must reject something the others admit, and no member may
/// repeat another. They combine with each other and with functions in the
/// `domain` (all must hold): the length first, then the characters in one pass over the bytes
/// (a 256-entry byte table; characters above ASCII are decoded only where
/// the accepted set admits some of them and not others), then `parsed`, then
/// the functions. A
/// rejected character is attributed to `chars`, else `forbid`, else
/// `case`. Validation allocates nothing.
///
/// The failure message names the key, never its characters:
/// `DisplayName: length not in 3..=30`,
/// `DisplayName: character not allowed by chars`. `Display` and the Serde
/// rejection append the length found or the first rejected character
/// (escaped as `char::escape_debug` does). With `error = Name`, `Name` is
/// an enum carrying what failed: `Length { length }`, and
/// `Chars`, `Forbid`, or `Case` with `{ character, offset }`, the byte
/// offset of that character; each variant has its own `message()`. Panics
/// (`of`, `+`) keep one static message per type naming every rejecting key
/// and callback: `DisplayName: friend value rejected by len, chars`.
///
/// ```
/// #[typekin::text(
///     len = 3..=30,
///     chars = [ascii_alphanumeric, ' ', '-', '_'],
///     error = DisplayNameError,
/// )]
/// struct DisplayName(String);
///
/// #[typekin::text(forbid = ascii_control, allow = '\t')]
/// struct FieldValue(String);
///
/// fn main() {
///     let rejected = DisplayName::try_from_str("Ada!").unwrap_err();
///     assert_eq!(
///         rejected,
///         DisplayNameError::Chars { character: '!', offset: 3 },
///     );
///     assert_eq!(
///         rejected.to_string(),
///         "DisplayName: character not allowed by chars: !",
///     );
///     assert!(FieldValue::try_from_str("a\tb").is_ok());
///     assert!(FieldValue::try_from_str("a\nb").is_err());
/// }
/// ```
///
/// # Literal macro
///
/// A text whose whole validation is a literal `domain` or declarative
/// constraints gets a literal macro named after the snake-cased type, as an
/// [`integral`] type does (`lit_name`, `lit_path`, `without = lit_macro`).
/// `chip_name!("smc")` checks the literal at compile time, in a `const` item
/// `cargo check` evaluates (`ChipName: literal rejected by len, chars:
/// "SMC"`), and builds the `String` at runtime without checking it again:
/// it is an expression, not a constant. `chip_name!(const "smc")` checks in
/// an inline `const` block instead, which only a build evaluates. Functions
/// in the `domain` leave it off: `with = lit_macro` turns it on, and each
/// must then be a `const fn`. With `parsed` (`FromStr` is not `const`) or
/// `konst = none` the flag is an error.
///
/// ```
/// #[typekin::text(len = 1..=8, chars = ascii_lowercase)]
/// struct ChipName(String);
///
/// fn main() {
///     let chip = chip_name!("smc");
///     assert_eq!(chip.as_str(), "smc");
/// }
/// ```
///
/// # Parsed text
///
/// `parsed = T`, with `T: FromStr`, validates with `T::from_str(text)` and
/// generates `parsed(&self) -> T`, which parses again: the layout stays a
/// `String`. The static message names `T`'s last segment
/// (`BindAddress: text not a SocketAddr`); `Display` of the error and the
/// Serde rejection append the `FromStr` error's `Display`, which `T::Err`
/// must implement; panics do not. With `error = Name`, `Name::Parse`
/// carries the `FromStr` error. Functions still take `&str`. A `FromStr`
/// that is not deterministic is the consumer's problem: `parsed()` panics
/// with `typekin parsed text invariant violated` when the text it once
/// accepted no longer parses.
///
/// ```
/// use std::net::SocketAddr;
///
/// #[typekin::text(parsed = std::net::SocketAddr, error = BindAddressError)]
/// struct BindAddress(String);
///
/// fn main() {
///     let bind = BindAddress::try_from_str("127.0.0.1:8080").unwrap();
///     let address: SocketAddr = bind.parsed();
///     assert_eq!(address.port(), 8080);
///
///     let rejected = BindAddress::try_from_str("localhost").unwrap_err();
///     assert_eq!(
///         rejected.to_string(),
///         "BindAddress: text not a SocketAddr: invalid socket address syntax",
///     );
/// }
/// ```
///
/// # Functions of your own
///
/// A function in the `domain` is a `fn(&str) -> bool`, called by a path as in
/// [`integral`]. It says only yes or no, so write one function per rule: the
/// error names the one that rejects. With `error = Name` and more than one
/// check, `Name` is an enum with a variant per function, named after it. The
/// Serde rejection names the function too, and appends the string, even with
/// `error = ()`. Panics (`of`, `+`) keep one static message that lists every
/// function.
///
/// ```
/// fn is_short(value: &str) -> bool {
///     return value.len() <= 16;
/// }
///
/// fn starts_with_a_letter(value: &str) -> bool {
///     return value.starts_with(|it: char| it.is_ascii_alphabetic());
/// }
///
/// #[typekin::text(
///     domain = self::is_short(_) & self::starts_with_a_letter(_),
///     error = UsernameError,
/// )]
/// struct Username(String);
///
/// fn main() {
///     let rejected = Username::try_from_str("1st").unwrap_err();
///     assert_eq!(rejected, UsernameError::StartsWithALetter);
///     assert_eq!(
///         rejected.to_string(),
///         "Username: value rejected by starts_with_a_letter",
///     );
/// }
/// ```
///
/// `try_insert`, `try_insert_str`, `try_replace_range`, `try_truncate`, and
/// `try_remove` panic as `String`'s methods do on an index outside the text
/// or inside a character.
///
/// `friend = typekin _(Source) -> Make`, where `Source` is a typekin text
/// type, converts through `Source::into_inner` and skips validation when
/// every literal of the source's `domain` is in the target's; otherwise it
/// validates. For a target with declarative constraints it skips them when
/// the source's `len` range and allowed characters lie within the
/// target's, or when every literal of the source's `domain` passes them;
/// `parsed` and functions are always checked. It skips only what a
/// source under `unsafe_code = allow` vouches for: a source under `deny`,
/// or any type whose published domain is not vouched, is validated in
/// full. `Self`, an explicit conversion, and a friend without
/// `Make` are errors.
///
/// The functions forwarding to the owner (`len`, `try_push`) are generated
/// as far as the owner has them; the generated traits do not use them.
///
/// `#[derive(Default)]` written below `#[typekin::text(..)]` is consumed:
/// typekin removes it from the derive list and generates `Default` and,
/// for a `String` or `&'static str`, `pub const EMPTY: Self` itself, both
/// the empty text without a runtime check. It is accepted without validation, with a `domain` that holds
/// `""`, or with declarative constraints whose `len` admits it; a domain
/// without `""`, such a `len`, `parsed`, and a function are errors.
/// Written above the attribute, the derive runs before typekin sees the
/// item and cannot reach the hidden field.
///
/// ```
/// #[typekin::text(domain = {"", "draft"})]
/// #[derive(Default)]
/// struct Note(String);
///
/// const BLANK: Note = Note::EMPTY;
/// assert_eq!(Note::default(), BLANK);
/// ```
///
/// With functions in the `domain`, opt in with `with = default_or_panic` (instead of
/// the derive): `Default` runs them on `""` and **panics** when they
/// reject it. There is no `EMPTY`. Without functions the flag is an error:
/// typekin decides `""` at expansion there. Both `Default` impls are
/// `const` under `konst = nightly` (nightly:
/// `#![feature(const_trait_impl, const_default)]`).
///
/// ```
/// fn is_short(value: &str) -> bool {
///     return value.len() < 4;
/// }
///
/// #[typekin::text(domain = self::is_short(_), with = default_or_panic)]
/// struct Code(String);
///
/// fn main() {
///     assert_eq!(Code::default().as_str(), "");
/// }
/// ```
#[proc_macro_attribute]
pub fn text(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand_hideable(
        attr,
        item,
        syn::parse2::<text::cfg::Cfg>,
        text::maker::ekran,
    );
}

/// Generates a capability protocol for a concrete relationship type.
///
/// # Inputs
///
/// - **Required item:** a non-generic struct, enum, or union.
/// - **Required argument:** `relation = Type`.
/// - Every friend grants `Make`, which `of` needs; `friend` adds further
///   capabilities.
/// - All other configuration arguments are optional.
///
/// # Configuration
///
/// - `value = Type`, `seal = Ident`, and `conversion = Ident`
/// - `friend = SPEC | [SPEC, ...]`
/// - `scope = self | _ | [visibility] module_name`
/// - `with = human_readable` as in [`integral`]
///
/// `SPEC` is `conversion(Source) -> Capability | [Capability, ...]`.
/// Omitting `scope` emits the protocol in an anonymous `const` scope.
#[proc_macro_attribute]
pub fn friends(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand::<friendship::Cfg, Item>(attr, item, friendship::ekran);
}

fn overlaid_integral(
    overlay: OverlayKind,
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let item = proc_macro2::TokenStream::from(item);
    let kind = match overlay_kind(overlay, &item) {
        Ok(kind) => kind,
        Err(error) => return error.into_compile_error().into(),
    };

    let parser = move |attr: proc_macro2::TokenStream| {
        let parser = |input: syn::parse::ParseStream| {
            return integral::cfg::Cfg::parse_kind_with_overlay(
                input,
                overlay,
                kind,
            );
        };
        return parser.parse2(attr);
    };

    return expand_hideable(attr, item.into(), parser, |attr, item| {
        integral::maker::ekran(Box::new(attr), item)
    });
}

/// The value kind a fixed-overlay entry point expands `item` as.
///
/// The kind decides friend expansion and flag defaults, so it is read from
/// the value field before the configuration is parsed. Only `point` accepts
/// an `f32`/`f64` field.
fn overlay_kind(
    overlay: OverlayKind,
    item: &proc_macro2::TokenStream,
) -> syn::Result<integral::cfg::Kind> {
    return match (float_field(item), overlay) {
        (None, _) => Ok(integral::cfg::Kind::Int),
        (Some(_), OverlayKind::Point) => Ok(integral::cfg::Kind::Float),
        (Some(span), overlay) => Err(syn::Error::new(
            span,
            format!(
                "the {} overlay requires an integer value field",
                overlay.name()
            ),
        )),
    };
}

/// The span of the item's first field type when it is `f32` or `f64`.
fn float_field(item: &proc_macro2::TokenStream) -> Option<proc_macro2::Span> {
    let item = syn::parse2::<ItemStruct>(item.clone()).ok()?;
    let field = item.fields.iter().next()?;
    return match crate::zmachinery::lib::peeled(&field.ty) {
        syn::Type::Path(path)
            if path
                .path
                .get_ident()
                .is_some_and(|it| F::of(&it.to_string()).is_some()) =>
        {
            Some(syn::spanned::Spanned::span(&field.ty))
        }
        _ => None,
    };
}

/// Parses `attr` and `item`, then expands them; an error becomes
/// `compile_error!`.
fn expand<C, I>(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
    ekran: fn(C, I) -> syn::Result<proc_macro2::TokenStream>,
) -> proc_macro::TokenStream
where
    C: Parse,
    I: Parse,
{
    let attr = match syn::parse::<C>(attr) {
        Ok(it) => it,
        Err(error) => return error.into_compile_error().into(),
    };
    let item = match syn::parse::<I>(item) {
        Ok(it) => it,
        Err(error) => return error.into_compile_error().into(),
    };
    return ekran(attr, item)
        .unwrap_or_else(|it| it.to_compile_error())
        .into();
}

/// Parses `attr` and `item`; where the family hides, parses them again with
/// `self::`/`super::` paths re-anchored for the private module. Then expands
/// them; an error becomes `compile_error!`.
fn expand_hideable<C, I>(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
    parse_attr: impl Fn(proc_macro2::TokenStream) -> syn::Result<C>,
    ekran: impl Fn(C, I) -> syn::Result<proc_macro2::TokenStream>,
) -> proc_macro::TokenStream
where
    C: hide::HideCfg,
    I: hide::Hideable,
{
    let attr = proc_macro2::TokenStream::from(attr);
    let item = proc_macro2::TokenStream::from(item);
    let expand = || {
        let cfg = parse_attr(attr.clone())?;
        let parsed = syn::parse2::<I>(item.clone())?;
        let (cfg, item) = match cfg.hide_in().module_for(parsed.ident()) {
            None => (cfg, parsed),
            Some(_) => hide::reparse(attr.clone(), item.clone(), &parse_attr)?,
        };
        return ekran(cfg, item);
    };
    return expand().unwrap_or_else(|it| it.to_compile_error()).into();
}
