// With `nightly`, generated code needs these in every crate that declares a
// type, and each doctest is one.
#![cfg_attr(
    feature = "nightly",
    doc(test(attr(feature(
        const_clone,
        const_cmp,
        const_convert,
        const_default,
        const_destruct,
        const_ops,
        const_trait_impl,
        const_unsigned_bigint_helpers,
        derive_const
    ))))
)]

extern crate core;

use syn::{
    Item,
    ItemEnum,
    ItemStruct,
    ItemTrait,
};

use crate::machinery::hide::expand_hideable;
use crate::machinery::runner::expand;
use crate::typ::float::maker::expand_float;
use crate::typ::numeric::overlay::{
    OverlayKind,
    overlaid_numeric,
};
use crate::typ::{
    bitflag,
    numeric,
    packed,
    text,
};
use crate::typing::{
    friendship,
    marker_tree,
};

mod domain;
mod machinery;
mod typ;
mod typing;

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
/// - `overlay = konst` (the default) or `without = konst`: whether generated
///   code can run in constants, for the whole declaration.
///   - `overlay = konst`: every call is `const` that typekin's minimum Rust version
///     (1.101) supports: constant validation, `try_make`, counter successors,
///     and primitive forwards such as `rotate_left`, `pow`, and `funnel_shl`.
///     Operators and friend construction remain runtime calls. With
///     `typekin`'s `nightly` feature, const traits, operators, friendship, and
///     nightly primitives are `const` too (`total_cmp` with `const_cmp`,
///     unsigned carry/borrow methods with `const_unsigned_bigint_helpers`);
///     the crate then needs the corresponding Rust feature gates.
///   - `without = konst`: disable configurable constness, including configurable reads,
///     for example when validation calls a runtime function. Numeric `raw`,
///     unvalidated `make` and `try_make`, required constants, and compile-time
///     proofs remain. Typekin never downgrades a call to fit a callback.
/// - `domain = SET`, `domain = FUNCTIONS`, or `domain = SET & FUNCTIONS`.
///   `SET` combines ranges, rosters (`{1, 3}`), multiples (`mul(3)`), and
///   integer functions (`abs in ..=3`, `abs !in ..=3`, `count_ones in {1}`,
///   `ilog2 in 3..=5`, `is_power_of_two`) with `!`, `&`, `|`, and parentheses:
///   `domain = (1..12 | 87..) & !{10} & !mul(3)`. `FUNCTIONS` are your own,
///   called on the value and joined by `&`: `self::is_even(_)` (below).
///   `domain = _` is every value, the same as no `domain`.
/// - `friend = SPEC | [SPEC, ...]`, where `SPEC` is
///   `[CAPABILITY + ... for] Type`: types that publish their values (below)
/// - `mapped = SPEC | [SPEC, ...]`, where `SPEC` is
///   `[CAPABILITY + ... for] function(Type) [-> INTEGER]`: any other type,
///   whose values are always checked (below)
/// - `without = PART | [PART, ...]`: the traits and methods that the type
///   doesn't have (below)
/// - `produce = CALLBACK(_) -> Type`: operators output `CALLBACK(raw)`, the
///   raw result, computed with the slot's arithmetic but never validated as
///   `Self` (a point's difference need not be a position); the target
///   validates. `produce = P`, the type's primitive (`produce = f64`),
///   outputs the raw result itself
/// - `overlay = OVERLAY | [OVERLAY, ...]`: what the type does, which traits
///   and methods it has besides the defaults, and how it stores its value
///   (below)
/// - `tree = NODE | [NODE | without = TRAITS, ...]`
/// - `round = half_away | floor | ceil`: how `Rescale` friends round
/// - `error_msg = "words"`: the rejection of a value in your own words (below)
///
/// The Cargo feature `nightly` of `typekin` changes the generated code of
/// every typekin type in the build, since Cargo unifies features. It lets the
/// code use what only a nightly compiler has: constness (above), the `step`
/// and `pattern_storage` overlays, and `math = core` for floats. It is off by
/// default.
///
/// `OVERLAY` is `int`, `circular`, `delta`, `sequential`, `wrapping`, `point`,
/// `nominal`, `counter`, `limit`, `saturating`, `checked`, `step`, `unsafe`
/// (below), a storage overlay (`plain_storage`, `enum_storage`,
/// `narrow_storage`, `niche_storage`, or `pattern_storage`), or a feature
/// such as `display` or `serde` (see
/// [Parts](#parts-overlay-and-without)). An overlay is only a name and takes
/// no settings. Overlays are layers over typekin's defaults, applied in
/// order: for each setting an overlay either has a say (sets it on, off, or to
/// a value) or has none (the layer below shows through). A later overlay with
/// a say brings back what an earlier one removed (`[point, circular]` is
/// circular; `[circular, point]` keeps only `-`; `[nominal, number_format]` is
/// a nominal type with number formats), and conflicts are checked on the
/// resolved result. `without` applies after all of them. Only overlays turn on
/// operators, `map`, the clamping constructors, the counter API (`FIRST`,
/// `next`, …), and `Step`.
///
/// A binary operator with a `Self` output gets its assignment (`^=` beside
/// `^`); `without = assign_ops` removes them all, and `produce` other than
/// `Self` and the `checked` overlay leave them out. `produce` and the
/// overlay's arithmetic apply to every right-hand side; a right-hand type with
/// an output or arithmetic of its own (`Current * Voltage` giving `Power`) is
/// written by hand as `impl Mul<Voltage> for Current`, which compiles beside
/// the generated operators. Binary operators share a generic impl over eligible
/// operands: a concrete `Voltage<D>` still
/// works, but a caller's open-ended `impl<E: Extra> Mul<E>` can overlap it
/// (E0119).
///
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
/// trusts. The names that move into the module must not start with a lowercase
/// letter, as the variables there do: the type's, its `const` parameters', the
/// tree's nodes', and those given with `error` and `value_name`.
///
/// Every type has `raw()`, under that name: its value as the primitive.
///
/// The `checked` overlay makes generated code report every failure instead
/// of panicking. It selects no arithmetic, so it stands beside any other
/// overlay, in either order (`overlay = [sequential, checked]`); a
/// fixed-overlay macro such as [`macro@sequential`] doesn't take it, so such a
/// type is written with [`integral`] or [`ieee_float`]. Under it, every operator returns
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
/// for `Within` friends, whose values are proven
/// valid at compile time, and still constructs without a runtime check.
/// `Sum` and `Product` collect into the operators' `Result`.
/// `default_or_panic` is an error, and so is the `step` overlay where a
/// step can fail.
///
/// The `step` overlay implements the nightly `core::iter::Step`, so ranges
/// of the type iterate. It needs `typekin`'s `nightly` feature, and the crate
/// `#![feature(step_trait)]`. Like `checked` it selects no arithmetic and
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
/// It takes every right-hand side its operator takes. `overlay = checked_all`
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
/// formatted and never carrying the value. `overlay = error` generates error
/// types for the fallible results instead of the raw value and `()`,
/// without growing any `Result`: the enum `{Type}Error` (`Invalid(Raw)` where there
/// is validation, `Unrepresentable` with a friend whose value may not fit
/// the raw type, `Arithmetic` under `checked`) for `try_make`,
/// `try_map`, `try_of`, and operators under `checked`, and the zero-sized
/// `{Type}ParseError` for `FromStr`. Both names are fixed. `try_into_*` keeps `()`. Each has
/// `message()`, the panic literal, `Display`, and `core::error::Error`;
/// `overlay = error` without anything to reject is an error. Every message
/// starts with that literal, and context only follows it after `: `: the
/// enum's `Display` appends the rejected value, and so does the rejection of
/// `overlay = serde`. Typekin's words never contain a quote or a backtick, so a
/// message can be matched with `starts_with` and embedded in a quoted field.
///
/// `error_msg = "retries must be 1 to 10"` words the rejection of a value, with or
/// without `overlay = error`, for
/// your users: what `try_make`'s error, `of`, `lit!`, and Serde report. It replaces
/// the whole literal (`RetryLimit: value not in 1..=10`); the other messages
/// keep the type's name. It is a literal without a quote or a backtick.
///
/// ```
/// #[typekin::integral(domain = 200..=60000, overlay = error)]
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
/// #[typekin::integral(
///     domain = 1..=10,
///     error_msg = "retries must be 1 to 10",
///     overlay = error,
/// )]
/// struct RetryLimit(u8);
///
/// let rejected = RetryLimit::try_make(50).unwrap_err();
/// assert_eq!(rejected.to_string(), "retries must be 1 to 10: 50");
/// ```
///
/// `into_*` and `From` on the primitive (so `u8::from(digit)` and
/// `digit.into()`) cover every primitive that holds all values the type
/// can hold: with a private field, the domain's bounds decide, so
/// `domain = 0..=9` on a `u128` converts into `u8`. The other targets get
/// `try_into_*` and `TryFrom` (`u8::try_from(w)`, `w.try_into()`), with
/// `Error = ()`. `overlay = core_ascii` (a `u8` only) forwards the ASCII
/// methods: `is_ascii_digit`, `eq_ignore_ascii_case`, `escape_ascii`, and
/// the validated `to_ascii_uppercase` and `to_ascii_lowercase`.
///
/// Every type implements the traits of `typekin-facet`, at
/// `::typekin::facet`. A declaration expands in one of two modes:
///
/// - **Stable** (the default): the type forwards to the facet traits wherever
///   that costs no constness: every function that can be `const` on stable
///   Rust stays an inherent `const fn`.
/// - **Nightly** (`typekin`'s `nightly` feature, unless `without = konst`): uses
///   `const` facet traits. A constant call stays inherent when the
///   corresponding trait is not const.
///
/// Both modes use `::typekin::proof` to publish the type's domain and support
/// proofs across modes (friends, packed fields, closure proofs). Keep the
/// dependency name `typekin`. Import `typekin::prelude::*` for the facet
/// traits' methods (including checked operators) and the domain traits
/// `IntKin`, `FloatKin`, and `TextKin`. `From`, ordinary operators, and
/// inherent `const fn`s such as `byte0()` need no import. The facet crate's
/// friend protocols take a token private to the expansion; it limits which
/// types the type's protocol accepts, not whether their published
/// domains are trusted, which only the source's domain decides.
///
/// Every integer-backed type publishes its domain as the constant of
/// `typekin::proof::IntKin`, `DOMAIN: IntDomain<Self>`. Its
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
/// `DOMAIN.domain_dsl()` is the domain as you would write it, for
/// people to read: the set, then the functions,
/// `(2..=4 | 8..10) & self::is_even(_)`. It is `_` where the type accepts
/// every value. A [`macro@packed`] record gives its fields,
/// `#[bits(0..8)] id: PageId`. Only a handwritten type can lack it (`None`).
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
/// With `overlay = error`, `rejected_by()` and `Display` name the first check
/// that rejects the value. They run the checks again to find it, so
/// validation itself pays nothing. For a function that has changed its
/// answer since, `Display` lists every check, as `message()` always does.
/// Under `without = konst`, functions need not be `const fn`, so a second run
/// cannot tell several of them apart: `Display` then names only the set or
/// lists every check, and there is no `rejected_by()`.
///
/// ```
/// const fn has_known_prefix(value: u32) -> bool {
///     return matches!(value / 100, 1 | 3);
/// }
///
/// #[typekin::integral(
///     domain = 100..=999 & self::has_known_prefix(_) & Self::is_assigned(_),
///     overlay = error,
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
/// Where the domain is one interval at every pointer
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
/// `friend = Make for Percent` lets `Percent` construct this type, as
/// `impl Make for Percent` reads. A `friend` is a primitive, or a type that
/// publishes its domain (`IntKin`), as every typekin type does. Its value is
/// its `raw()`. Anything else is a compile error. Only a type that also
/// vouches for its domain, as typekin types do with the `unsafe` overlay,
/// skips a check; any other is checked like a `mapped` one. For any other
/// type, such as `Duration`, name a function under `mapped`:
///
/// ```
/// use std::time::Duration;
///
/// #[typekin::integral(domain = ..=100)]
/// struct Percent(u8);
///
/// const fn minutes(it: Duration) -> u64 {
///     return it.as_secs() / 60;
/// }
///
/// #[typekin::integral(
///     domain = ..=1000,
///     friend = [Make for Percent, u16],
///     mapped = Make for self::minutes(Duration) -> u64,
/// )]
/// struct Score(u16);
///
/// fn main() {
///     assert_eq!(Score::of(Percent::try_make(7).unwrap()).raw(), 7);
///     assert_eq!(Score::of(Duration::from_secs(120)).raw(), 2);
/// }
/// ```
///
/// A `friend` that vouches skips the validation its domain proves
/// unnecessary; a `mapped` type is always validated. `Within` and `Rescale`
/// need a proof, so only `friend` takes them. `Make` rejects a value the raw
/// type cannot hold.
/// `Rel`, `Math`, and `Bit` cannot reject one, so rustc proves that every
/// value fits. A friend without a capability gets `Math`. `Math` expands to `Make` and `Bit` for integral friends,
/// and `Bit` implies `Make`:
/// `of(friend)` panics on an invalid one and `try_of(friend)` returns it
/// (`Result<Self, Raw>`, or `{Type}Error` with `overlay = error`), with or without `checked`.
/// For an integer friend whose value may not fit the raw type, the error is
/// `Option<Raw>`: `Some` holds the rejected raw value, and `None` means that
/// the value does not fit. `{Type}Error` has `Unrepresentable` instead.
/// The type's own primitive is a friend without being declared: `Math`,
/// `Bit` (integers), and `Rel` under `int` and `wrapping`, `Rel` under
/// `limit`, nothing under the other overlays, and `Make` for an
/// unvalidated type. Declaring it (`friend = Math for u8`) adds
/// capabilities. Where the type compares with its primitive,
/// `overlay = primitive_left` also lets the primitive compare with the type
/// (`len > limit` beside `limit < len`); without the primitive's `Rel` that
/// is an error.
///
/// A non-generic type derives its same-type `PartialEq`, so its constants
/// match as patterns (`match status { TIMEOUT => .., _ => .. }`); its other
/// comparisons stay friend impls. Generic types, whose derive would bound
/// their parameters, compare with themselves through a handwritten impl and
/// do not match constants.
///
/// `Within for Source` has rustc prove at compile time that every value of
/// `Source` (an integer-backed type, a bitflag value type, a packed record, or
/// a primitive integer) lies in the domain; a failed proof is a compile error
/// naming a counterexample. A primitive, or a type that vouches for its
/// domain, then constructs without validation. `Within` implies `Make`. A
/// float source is an error. A generic target proves where it is instantiated
/// (`cargo build` reports a failure) unless its proof names none of its
/// parameters, which `cargo check` then reports.
///
/// Proofs read a source as `<Source as ::typekin::proof::IntKin>::DOMAIN`,
/// however it was imported, and run engines that `typekin-proof` compiles
/// once. The published domain is `domain`, or every raw value where the
/// value field is visible or nothing is validated:
///
/// - `signed()` and `bits()` describe the raw integer.
/// - `form()` is `Ok(IntForm)` for a representable domain: the union
///   of its pieces, each an `IntPiece { lo, hi, step }` holding
///   `lo, lo + step, …, hi`, with ends in sign and magnitude (`IntValue`),
///   sorted by `lo`. An `Err` says why there is none.
/// - `table()` gives membership for each 8-bit value (index `i + 128` for
///   signed values), or `None` for wider types or non-const validation.
/// - `min()` and `max()` are the extremes, and `domain_dsl()` is the domain
///   as written (above).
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
/// #[typekin::integral(domain = ..=255, friend = Within for Percent)]
/// struct Byte(u16);
///
/// fn main() {
///     assert_eq!(Byte::of(Percent::try_make(42).unwrap()).raw(), 42);
/// }
/// ```
///
/// `Rescale for Source` maps the source's hull linearly onto the
/// target's: `Percent::rescale(channel)` instead of
/// `((v * 100 + 127) / 255)` and an `expect`. The hull is the least and the
/// greatest value of a domain that must be one interval at every pointer
/// width on both sides: a primitive source's whole type (decided at
/// expansion), a typekin type's from the domain it publishes
/// (proven by rustc, which reports a source with holes or a single value as
/// a compile error), and the target's domain, or its raw type without one.
/// A float source (`f32`, `f64`, or a float-backed type) is an error: a linear
/// map rounds in floating point. The value rounds half away from zero, or
/// as `round = floor | ceil` says for all `Rescale` friends of the
/// type, computed exactly in 128 bits (a 256-bit product where a span
/// exceeds 64 bits), so `u64` and `u128` sources never overflow. The result
/// is built without a runtime check, behind a `debug_assert!`. `Rescale`
/// grants no `Make` (`of` would cast, not scale) and keeps `rescale` under
/// `checked`. A target with functions in its domain or
/// holes rejects it.
///
/// ```
/// #[typekin::integral(domain = ..=255)]
/// struct Channel(u16);
///
/// #[typekin::integral(
///     domain = ..=100,
///     friend = [Rescale for Channel, Rescale for u64],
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
/// `overlay = max_proof_budget` raises that to 256 (16 parts). Domains of
/// intervals, holes, lenses, and multiples (`mul`, `rem_euclid`) qualify;
/// `<<`, `>>` and the bit operators also use the known bits of the domain.
/// `without = proven` turns proofs off. The operators of a `saturating` type
/// never validate: they stop at the bounds of the domain. Under `checked`
/// nothing is proven.
///
/// Typekin can't look into the functions of a domain, but the compiler can run
/// them. Where there are at most 256 values to try (every `u8` or `i8`, or a
/// wider type whose domain admits at most 256 values without its functions)
/// and the validation runs in constants (the default), it tries all of them
/// for each operation that your program uses. An operation whose results are
/// all valid skips its check, and the others keep it: the answer never stops
/// the build. A right-hand side that can be any value of a primitive is tried
/// on `u8` and `i8` only. Your function then runs while your program is
/// compiled, so it must not panic for a value that the rest of the domain
/// admits.
///
/// ```
/// const fn is_even(value: u8) -> bool {
///     return value % 2 == 0;
/// }
///
/// // `+` and `&` need no check here, and `/` does.
/// #[typekin::integral(domain = self::is_even(_))]
/// struct Even(u8);
///
/// fn main() {
///     let six = Even::try_make(6).unwrap();
///     assert_eq!((six + six).raw(), 12);
///     assert_eq!((six & 0b11).raw(), 2);
/// }
/// ```
///
/// Storage: the private field is `NonZero` when the domain excludes zero
/// (`without = non_zero` keeps the primitive), and the primitive otherwise.
/// With the `unsafe` overlay, a private validated field whose domain hull
/// holds at most 256 values at every pointer width, narrower than the raw
/// type, is stored as a generated `{Type}Storage` enum instead, so rustc knows
/// the range; `size_of` is unchanged. A storage overlay chooses instead. It
/// has a say on nothing else, so it stands beside any other overlay
/// (`overlay = [sequential, niche_storage]`), and the last one wins:
///
/// - `plain_storage`: the primitive, or `NonZero` for a domain without
///   zero; never an enum.
/// - `enum_storage`: the enum, also without the `unsafe` overlay, up to
///   256 values.
/// - `narrow_storage`: the narrowest primitive of the same signedness that
///   holds the hull, which changes `size_of`; with the `unsafe` overlay,
///   where the hull holds at most 256 values, an enum over that
///   primitive, so `Option<W>` can keep the size of `W` too.
/// - `niche_storage` and `pattern_storage` (below).
///
/// `raw()` always returns the declared primitive. `AsRef<raw>` exists on
/// primitive and `NonZero` storage only. Any other storage, the automatic enum
/// included, has nothing to lend, and the type keeps its other conversions.
/// `plain_storage` gives a type the borrow in every build.
///
/// Two opt-in storages give `Option<W>` the size of `W` where the domain
/// leaves a value out; each needs a private field and generated field
/// access, and has no `AsRef<raw>`:
///
/// - `niche_storage`: a domain that admits 0 and excludes some value
///   at every pointer width (one without 0 is `NonZero` already) is stored
///   in `NonZero` with an excluded value moved onto 0: `!raw` when unsigned
///   `MAX` or signed `-1` is excluded, `raw ^ MIN` when signed `MIN` is,
///   else `raw.wrapping_sub(e)` for the excluded `e` past the hull or next
///   to a hole, per pointer width where that differs. Reads decode and
///   writes encode, one instruction each (comparisons are free under `!`
///   and `^ MIN`); `Option<Option<W>>` stays wider. Without the `unsafe`
///   overlay writes test `NonZero::new`. Bitflag value types take it through
///   their nested `integral = [overlay = niche_storage]`.
/// - `pattern_storage`: the field is `core::pat::pattern_type!(raw is
///   lo..=hi)` over the domain's hull (one hull at every pointer width,
///   narrower than the raw type, any size), so rustc and LLVM know the range
///   with no decoding, and every value past the hull is a niche
///   (`Option<Option<W>>` keeps the size too). Pattern types are an incomplete
///   nightly feature: it needs `typekin`'s `nightly` feature, and the crate
///   declaring the type `#![feature(pattern_types)]`, which typekin cannot
///   enable. Writes and
///   reads `transmute` (U6): it also needs the `unsafe` overlay
///   (`overlay = [pattern_storage, unsafe]`), writes after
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
/// #[typekin::integral(domain = ..=4_000_000_000, overlay = niche_storage)]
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
/// Generated code is safe by default, and the type is unvouched, so targets
/// of its friendships validate its values. The `unsafe` overlay changes that
/// for this one type. It has a say on nothing else, so it stands beside any
/// other overlay, in any position. A fixed-overlay macro takes it too:
///
/// ```
/// #[typekin::sequential(domain = ..=100, overlay = unsafe)]
/// struct Percent(u8);
///
/// fn main() {
///     assert_eq!(Percent::try_make(50).unwrap().raw(), 50);
/// }
/// ```
///
/// With it, integer generated code uses
/// `unsafe` where it rests on a validation that has run or a proof, telling
/// LLVM the domain (`assert_unchecked` on reads, `NonZero::new_unchecked`,
/// `unchecked_add` for proven operations, `transmute` into enum and pattern
/// storage). Each such fact is `debug_assert!`ed first, and typekin's
/// proofs are verified once in typekin's own tests. The catch: a value
/// outside its domain, which only user `unsafe` code (`transmute`, FFI)
/// can build, is undefined behavior at its first read or construction, not
/// merely an invalid value. It also vouches for the type's published domain
/// (its `IntKin` constant calls the `unsafe` `vouched()`), so `Within`,
/// `Rescale`, `typekin`, and packed targets trust it.
/// Generated `unsafe` is reported at the type's name, so a crate with
/// `#![forbid(unsafe_code)]` (or `deny`) rejects it there.
///
/// Whoever builds has the last word. The environment variable
/// `TYPEKIN_UNSAFE` (on the command line, in CI, or in a workspace's
/// `.cargo/config.toml` `[env]`) holds for every typekin type of the build,
/// dependencies included:
///
/// - unset, empty, or `auto`: each type decides with its overlay.
/// - `always_forbidden`: no type uses `unsafe`. `pattern_storage`, which has
///   no safe form, is then an error that names the variable.
/// - `always_required`: every type uses `unsafe`, as if it had the overlay.
///   The size of an `Option` can change, a type with a small domain can lose
///   its `AsRef<raw>` (`plain_storage` keeps it), and a crate with
///   `#![forbid(unsafe_code)]` fails to compile.
///
/// Any other value fails the build. Changing it rebuilds this crate.
///
/// The functions forwarding to `core` come in groups. Integers have
/// `core_bits` (bit queries and operations, `BITS`), `core_bytes` (byte
/// order), and `core_math` (`abs`, `pow`, `div_euclid`, `midpoint`, …) by
/// default, and with `overlay = core_overflow` also `wrapping_*`,
/// `saturating_*`, `overflowing_*`, and `strict_*`; the restricted overlays
/// turn them all off. Floats have `core_float` and `float_math`, and a `u8`
/// can have `core_ascii`. A caller who wants
/// their own `count_ones` writes `without = core_bits` and defines the
/// methods they need. The bit-access methods (`bit_access`; unsigned only)
/// read the raw value in parts: `byte{i}`, `word{i}`, `dword{i}`, and
/// `qword{i}`. Only unsigned integers have `funnel_shl` and `funnel_shr`.
///
/// The item and its field take doc comments and lint attributes (`allow`,
/// `expect`, `warn`, `deny`, `forbid`). `#[derive]` of `Debug`, `PartialEq`,
/// `Eq`, `PartialOrd`, `Ord`, or `Hash` replaces typekin's own, so it needs
/// its part off (`without = debug` beside `#[derive(Debug)]`). `Copy` and
/// `Clone` are always typekin's: generated code copies the value, and
/// `without` can't remove them. Every other attribute, a `#[repr]` or another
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
/// `overlay = default_or_panic` (instead of the derive): `Default` validates
/// zero at runtime and **panics** when validation rejects it. Without
/// functions, or under `checked`, that is an error. Both are
/// a `const impl` with the `nightly` feature, like the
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
/// #[typekin::integral(domain = self::is_small(_), overlay = default_or_panic)]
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
/// #[typekin::integral(without = konst)]
/// struct Wide(u64);
///
/// let value = Wide::make(1u64 << 32);
/// #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
/// assert_eq!(value.try_into_usize(), Err(()));
/// #[cfg(target_pointer_width = "64")]
/// assert_eq!(value.into_usize(), (1u64 << 32) as usize);
/// ```
///
/// A `mapped` function must be a `fn(Source) -> Primitive`, and const
/// friendship also requires a const function. One that returns another
/// integer declares it after `->`. Its value is then tested before the cast,
/// so a value that the raw type cannot hold is rejected, never truncated:
///
/// ```
/// use std::time::Duration;
///
/// const fn minutes(it: Duration) -> u64 {
///     return it.as_secs() / 60;
/// }
///
/// #[typekin::integral(
///     domain = ..=1000,
///     mapped = Make for self::minutes(Duration) -> u64,
/// )]
/// struct Score(u16);
///
/// fn main() {
///     let minutes = |it: u64| Duration::from_secs(it * 60);
///     assert_eq!(Score::try_of(minutes(2)).map(Score::raw), Ok(2));
///     assert_eq!(Score::try_of(minutes(1001)).unwrap_err(), Some(1001));
///     // As a `u16`, this would be a valid 0.
///     assert_eq!(Score::try_of(minutes(65_536)).unwrap_err(), None);
/// }
/// ```
///
/// Only `Make` takes an integer that may not fit. `Rel`, `Math`, and `Bit`
/// cannot reject a value, so they need one that always fits.
///
/// Incorrect input and output types are rejected:
///
/// ```compile_fail
/// struct Source;
/// fn convert(_: u16) -> u32 { 0 }
/// #[typekin::integral(without = konst, mapped = Make for convert(Source))]
/// struct Value(u32);
/// # fn main() {}
/// ```
///
/// ```compile_fail
/// struct Source;
/// fn convert(_: Source) -> u16 { 0 }
/// #[typekin::integral(without = konst, mapped = Make for convert(Source))]
/// struct Value(u32);
/// # fn main() {}
/// ```
///
/// Const friendship (the `nightly` feature) also rejects a non-const function.
/// Without the feature, this compiles:
///
#[cfg_attr(feature = "nightly", doc = "```compile_fail")]
#[cfg_attr(not(feature = "nightly"), doc = "```")]
/// struct Source;
/// fn convert(_: Source) -> u32 { 0 }
/// #[typekin::integral(mapped = Make for convert(Source))]
/// struct Value(u32);
/// # fn main() {}
/// ```
///
/// # Parts: `overlay` and `without`
///
/// Every trait and every group of methods that typekin generates is a *part*.
/// `overlay` turns on groups of parts (*features*), and `without` removes
/// groups and single parts.
///
/// On by default:
///
/// | Group or single part | Parts |
/// | --- | --- |
/// | `debug` | |
/// | `equality` | `partial_eq`, `eq`, `hash` |
/// | `ordering` | `partial_ord`, `ord` |
/// | `number_format` | `binary`, `octal`, `lower_hex`, `upper_hex`, `lower_exp`, `upper_exp`; floats only the last two |
/// | `from_str` | |
/// | `conversions` | `into`, `try_into`, `as_ref` |
/// | `bit_access` | unsigned integers only |
/// | `core_methods` | `core_bits`, `core_bytes`, `core_math`; floats `core_float`, `float_math` |
/// | `sum_ops` | `sum`, `product`; floats only |
/// | `konst` | whether generated code can run in constants |
///
/// Off by default:
///
/// | Group or single part | Parts |
/// | --- | --- |
/// | `display` | |
/// | `serde` | `serialize`, `deserialize` |
/// | `error` | the types `{Type}Error` and `{Type}ParseError` |
/// | `primitive_left` | |
/// | `core_overflow` | `core_wrapping`, `core_saturating`, `core_overflowing`, `core_strict`; integers only |
/// | `core_ascii` | `u8` only |
/// | `checked_all` | |
/// | `default_or_panic` | |
/// | `max_proof_budget` | integers only |
///
/// Only for `without`, since overlays such as `int` decide about them:
///
/// | Group or single part | Parts |
/// | --- | --- |
/// | `math_ops` | `add`, `sub`, `mul`, `div`, `rem`, `neg` |
/// | `bit_ops` | `bit_and`, `bit_or`, `bit_xor`, `not`, `shl`, `shr` |
/// | `assign_ops` | `add_assign`, … `shr_assign`, one for each binary operator |
/// | `clamped` | `make_clamped`, `from_f64_clamped` |
/// | `map`, `self_math`, `self_bit`, `proven`, `non_zero` | |
///
/// Names can also be written like the trait: `LowerHex` is `lower_hex`.
///
/// A feature gives the type those of its parts that the type can have, and is
/// an error where none is left: `core_ascii` on a `u16`, or `ordering` on a
/// circular type. What is only on by default is left out silently.
///
/// `without` applies after all overlays, wherever it is written. It removes an
/// operator with all of its right-hand sides, its assignment, and its
/// `checked_*` form. **Typekin doesn't check whether the type still compiles**:
/// `without = partial_eq` leaves `Eq`, which needs `PartialEq`, and rustc
/// reports it. That is for writing the trait yourself; to have no equality at
/// all, use `without = [equality, ordering]`. Generated code never calls a part
/// that can be removed, so a missing part never changes what the others do.
/// With the `nightly` feature the other comparisons are `const`, so your own
/// `PartialEq` must be `const` too, or the type needs `without = konst`.
///
/// ```
/// #[typekin::integral(
///     overlay = [sequential, display],
///     without = [debug, number_format],
/// )]
/// struct Ticket(u32);
///
/// impl std::fmt::Debug for Ticket {
///     fn fmt(
///         &self,
///         formatter: &mut std::fmt::Formatter<'_>,
///     ) -> std::fmt::Result {
///         return write!(formatter, "#{self}");
///     }
/// }
///
/// assert_eq!(format!("{:?}", Ticket::make(7)), "#7");
/// ```
#[proc_macro_attribute]
pub fn integral(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand_hideable(
        attr,
        item,
        syn::parse2::<numeric::cfg::Cfg>,
        |attr, item: ItemStruct| numeric::maker::ekran(Box::new(attr), item),
    );
}

/// Generates an `f32` or `f64` newtype that treats special values exactly as
/// the primitive does.
///
/// **ATTENTION:** Usually, using floats for anything that needs to be exact, or
/// can be, is a bad idea, even if it may have fractional parts (time, currency,
/// money, age, …). Count the smallest unit in an integer type instead, such as
/// cents or milliseconds.
///
/// If you do not want to deal with `-0.0`, then prefer [`normalized_float`]. It
/// stores `-0.0` as `0.0` and rejects NaN, so its values can always be compared,
/// sorted and hashed. Per write, that costs one addition and at most one check
/// for NaN.
///
/// This macro keeps both:
///
/// - `-0.0` equals `0.0` but behaves differently: `1.0 / 0.0` is infinity and
///   `1.0 / -0.0` is negative infinity.
/// - NaN is not equal to anything, not even to itself.
///
/// So the type has no `Eq`, `Ord` or `Hash` if its domain allows NaN or both
/// zeros, as `0.0..=1.0` does.
///
/// # Inputs
///
/// - **Required item:** a tuple struct with exactly one `f32` or `f64` field.
///   Generic float structs require that value field to be private.
/// - Every configuration argument of [`integral`], all optional, plus `math`.
///
/// Floats share the integral configuration. Differences:
///
/// - `overlay` takes only `int`, `point`, `checked`, `unsafe`, and the
///   features that a float can have.
/// - There are no parts that only integers have: proofs, `NonZero` storage,
///   the integer `core_*` groups, `core_ascii`, `bit_access`, the bitwise
///   operators, and binary, octal, and hexadecimal formatting.
/// - `domain` uses float constants (`0.0..=1.0 & !{0.5} & is_finite`).
///   Ranges, rosters, and multiples reject NaN; their complements (`!{0.5}`)
///   admit it. Values keep the sign of zero: `-0.0 == 0.0`, but
///   `1.0 / -0.0` is negative infinity, and a domain may admit one zero
///   alone. `Eq`, `Ord`, and `Hash` need a domain that rejects NaN and
///   admits at most one zero, and a private value field. Other types have
///   only `PartialEq` and `PartialOrd`. Use
///   [`normalized_float`] to reject NaN and store `-0.0` as `+0.0`, or
///   [`total_float`] to order all bit patterns, including NaNs.
/// - `math = core | std` selects where `floor`, `sqrt`, … come from in
///   domains and the `float_math` API, and turns `float_math` on: `std` uses
///   inherent methods; `core` uses `core::fNN::math` (no_std,
///   `#![feature(core_float_math)]`) and needs `typekin`'s `nightly` feature.
///   Without `math` there are only the functions of stable `core`.
/// - `Math` friends grant `Make` and arithmetic only; `Bit` is rejected.
///   `Within for Source` takes a float source of the same primitive kind,
///   an `f32` source into an `f64` target, or an integer source whose every
///   value is exactly representable in the target (|v| ≤ 2^24 for `f32`,
///   2^53 for `f64`, or larger multiples of a sufficient power of two),
///   whose every number (NaN and each zero included) the target admits; a
///   refutation names the first inexact value. Typekin computes a float
///   only where the conversion is exact: an `f64` source into `f32` is an
///   error, floats take no `Rescale`, and an integer target rejects a float
///   `Within` source. The `unsafe` overlay decides only whether the type
///   vouches for its published domain (U8), as for `text` and `packed`.
/// - Floats add `Neg`, `LowerExp`/`UpperExp`, `Sum`/`Product` (one validation
///   per call), `core_float` methods, and exact float-to-integer `try_into_*`.
/// - `without = core_float` and `without = float_math` remove those groups,
///   as `without = core_bits` and the other groups do for integers.
/// - `#[derive(Default)]` and `overlay = default_or_panic` build `+0.0`, as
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
/// #[typekin::ieee_float(domain = 0.0..=1.0)]
/// struct Unit(f64);
///
/// assert_eq!(Unit::make_clamped(-3.0).raw(), 0.0);
/// assert_eq!(Unit::make_clamped(f64::INFINITY).raw(), 1.0);
/// ```
///
/// ```
/// #[typekin::ieee_float(without = konst)]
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
/// #[typekin::ieee_float(without = konst, domain = 1.0..=10.0)]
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
/// #[typekin::ieee_float(without = konst, domain = 0.0..=1.0)]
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
/// #[typekin::ieee_float(without = konst)]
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
/// #[typekin::ieee_float(without = konst, domain = 1.0..=10.0)]
/// pub struct Exposed(pub f64);
///
/// fn sort<T: Ord>(values: &mut [T]) {
///     values.sort();
/// }
///
/// fn main() {
///     sort(&mut [Exposed(2.0), Exposed(1.0)]);
/// }
/// ```
#[proc_macro_attribute]
pub fn ieee_float(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand_float(attr, item, numeric::cfg::Cfg::parse_ieee_float);
}

/// Generates an `f32` or `f64` newtype ordered by the primitive's
/// `total_cmp`.
///
/// **ATTENTION:** Usually, using floats for anything that needs to be exact, or
/// can be, is a bad idea, even if it may have fractional parts (time, currency,
/// money, age, …). Count the smallest unit in an integer type instead, such as
/// cents or milliseconds.
///
/// Takes the same item and configuration as [`ieee_float`], with these
/// differences:
///
/// - `Eq`, `Ord`, and `Hash` default on even with NaNs or a public field.
///   Equality and hashing use `to_bits()`: negative zero sorts before
///   positive zero, and NaNs compare equal exactly when their bits match.
///   `PartialOrd` always returns `Some`, even with `without = ord`.
/// - Raw floats cannot be `Rel` friends in either direction: primitive
///   equality merges the zeros. Wrap both operands for total comparison,
///   or compare their raw values for primitive semantics. Other `Rel`
///   conversions must preserve the friend's equality and order.
/// - Domains and arithmetic retain [`ieee_float`] semantics. Arithmetic need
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
    return expand_float(attr, item, numeric::cfg::Cfg::parse_total_float);
}

/// Generates an `f32` or `f64` newtype that rejects NaN and stores `-0.0`
/// as `+0.0`.
///
/// **ATTENTION:** Usually, using floats for anything that needs to be exact, or
/// can be, is a bad idea, even if it may have fractional parts (time, currency,
/// money, age, …). Count the smallest unit in an integer type instead, such as
/// cents or milliseconds.
///
/// Takes the same item and configuration as [`ieee_float`], with these
/// differences:
///
/// - Validation rejects NaN whatever the domain: `domain = D` validates
///   `(D) & !is_nan` where `D` admits a NaN, and a type without a domain
///   validates `!is_nan`. `try_make` therefore always reports failure.
/// - Every write stores `-0.0` as `+0.0`, results that skip validation
///   included, so equal values have equal bits. The domain must admit
///   both zeros or neither, and a function in it gets the value as it is
///   stored, never `-0.0`.
/// - `Eq`, `Ord`, and `Hash` default on; hashing uses `to_bits()`. As for
///   [`ieee_float`], they need a private value field.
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
    return expand_float(attr, item, numeric::cfg::Cfg::parse_normalized_float);
}

/// Generates an integral newtype with the fixed `circular` overlay.
///
/// Equivalent to `#[typekin::integral(overlay = circular, ...)]`: it takes the
/// item and every configuration argument of [`integral`]. Beside
/// `circular`, its `overlay` takes `unsafe` and every feature, but no other role.
#[proc_macro_attribute]
pub fn circular(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return overlaid_numeric(OverlayKind::Circular, attr, item);
}

/// Generates an integral newtype with the fixed `delta` overlay.
///
/// Equivalent to `#[typekin::integral(overlay = delta, ...)]`: it takes the
/// item and every configuration argument of [`integral`]. Beside
/// `delta`, its `overlay` takes `unsafe` and every feature, but no other role.
#[proc_macro_attribute]
pub fn delta(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return overlaid_numeric(OverlayKind::Delta, attr, item);
}

/// Generates an integral newtype with the fixed `sequential` overlay.
///
/// Equivalent to `#[typekin::integral(overlay = sequential, ...)]`: it takes the
/// item and every configuration argument of [`integral`]. Beside
/// `sequential`, its `overlay` takes `unsafe` and every feature, but no other role.
#[proc_macro_attribute]
pub fn sequential(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return overlaid_numeric(OverlayKind::Sequential, attr, item);
}

/// Generates an integral newtype with the fixed `wrapping` overlay.
///
/// Equivalent to `#[typekin::integral(overlay = wrapping, ...)]`: it takes the
/// item and every configuration argument of [`integral`]. Beside
/// `wrapping`, its `overlay` takes `unsafe` and every feature, but no other role.
#[proc_macro_attribute]
pub fn wrapping(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return overlaid_numeric(OverlayKind::Wrapping, attr, item);
}

/// Generates an integral or float newtype with the fixed `point` overlay.
///
/// Equivalent to `#[typekin::integral(overlay = point, ...)]`, or on an
/// `f32`/`f64` field to `#[typekin::ieee_float(overlay = point, ...)]`: it takes
/// the item and every configuration argument of [`integral`] (of [`ieee_float`] for
/// a float field). Beside `point`, its `overlay` takes `unsafe` and every feature, but no
/// other role.
///
/// Float points also omit `Neg`, `Sum`, `Product`, and the
/// `core_float`/`float_math` methods.
#[proc_macro_attribute]
pub fn point(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return overlaid_numeric(OverlayKind::Point, attr, item);
}

/// Generates an integral newtype with the fixed `nominal` overlay: a value
/// that is only told apart from others, such as an identifier, a port, or a
/// header field.
///
/// Equivalent to `#[typekin::integral(overlay = nominal, ...)]`: it takes the
/// item and every configuration argument of [`integral`]. Beside
/// `nominal`, its `overlay` takes `unsafe` and every feature, but no other role.
///
/// A nominal value keeps construction, `raw()`, `Eq`, `Hash`, `Debug`, `Copy`,
/// and `Clone`, and drops every operator, linear ordering, conversion, number
/// format, `AsRef`, `FromStr`, `map`, and the clamping constructors.
/// Like `point` it selects no arithmetic.
///
/// ```
/// #[typekin::nominal(overlay = display)]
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
    return overlaid_numeric(OverlayKind::Nominal, attr, item);
}

/// Generates an integral newtype with the fixed `counter` overlay: a value
/// that only ever steps by one, such as an identifier, a generation, or a
/// revision.
///
/// Equivalent to `#[typekin::integral(overlay = counter, ...)]`: it takes the
/// item and every configuration argument of [`integral`]. Beside
/// `counter`, its `overlay` takes `unsafe` and every feature, but no other role.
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
/// use typekin::prelude::*;
///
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
    return overlaid_numeric(OverlayKind::Counter, attr, item);
}

/// Generates an integral newtype with the fixed `limit` overlay: a bound that
/// other values are checked against, such as a capacity, a maximum length, or
/// a retry budget.
///
/// Equivalent to `#[typekin::integral(overlay = limit, ...)]`: it takes the
/// item and every configuration argument of [`integral`]. Beside
/// `limit`, its `overlay` takes `unsafe` and every feature, but no other role.
///
/// A limit keeps linear ordering, comparison with its primitive on the right
/// (`limit < len`; `overlay = primitive_left` adds `len > limit`), and the
/// lossless conversions (`into_*`, `From`). It drops every operator, so no
/// `limit * 2` can leave the domain at run time, and `Neg`, the `core_*`
/// methods, and the fallible conversions (`try_into_*`, `TryFrom`;
/// `overlay = conversions` restores them). Like `point` it has no say about
/// arithmetic or ordering.
///
/// ```
/// use typekin::prelude::*;
///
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
    return overlaid_numeric(OverlayKind::Limit, attr, item);
}

/// Generates an integral newtype with the fixed `saturating` overlay: a
/// quantity whose arithmetic stops at the ends of its domain, such as a
/// volume, a brightness, or a health bar.
///
/// Equivalent to `#[typekin::integral(overlay = saturating, ...)]`: it takes the
/// item and every configuration argument of [`integral`]. Beside
/// `saturating`, its `overlay` takes `unsafe` and every feature, but no other role.
///
/// `+`, `-`, `*`, `/`, their assignments, and signed `Neg` saturate at the
/// bounds of the domain, not the primitive's:
/// the primitive's `saturating_*` result clamped into the domain, which is
/// the exact result clamped. No result fails validation, with or without
/// `checked`, so only division by zero can fail, as division does; a domain
/// without zero leaves no check. The domain must be one interval at every
/// pointer width, without functions. `%` and the bitwise operators
/// have no saturating form and are left out. The `checked_*`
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
    return overlaid_numeric(OverlayKind::Saturating, attr, item);
}

/// Generates a sealed hierarchy of marker traits and zero-sized leaf structs.
///
/// # Inputs
///
/// - **Required item:** a non-generic, safe, empty trait without supertraits.
///   It is the root seal.
/// - **Required attribute:** one or more marker nodes.
/// - **Optional attributes:** `without = TRAIT | [TRAIT, ...]`, anywhere among
///   the nodes. The seal and node names are always the caller's.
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
/// `hash`, `partial_ord`, `ord`. Remove a trait together with those that need it
/// (`copy` needs `clone`); otherwise rustc reports the missing one. These supertraits make branches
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
/// - `overlay = konst` (the default) or `without = konst`, as in [`integral`],
///   also applies to the value type, so `integral = [..]` doesn't take it. Even
///   with `without = konst`, functions in the nested
///   `domain` must be `const fn` to validate the named flag constants.
/// - `value_name = Ident` (default `{Enum}Value`)
/// - `serde = auto | name | value`: `Serialize` and `Deserialize` for the
///   enum and the value type, as names, hexadecimal unknown bits included,
///   for human-readable formats and the raw value otherwise (`auto`), always
///   names (`name`), or always the raw value (`value`)
/// - `friend = SPEC | [SPEC, ...]` and `mapped = SPEC | [SPEC, ...]`, as in
///   [`integral`], with `Bit` as the only capability
/// - `overlay = OVERLAY | [OVERLAY, ...]`: the features `debug`, `hash`,
///   and `konst` (on by default), `display` (off by default, for both types),
///   `error` (off by default: the value type's error types `{Value}Error` and
///   `{Value}ParseError`), and
///   `unsafe`: the code generated for the value type may use `unsafe`, as in
///   [`integral`]
/// - `without = PART | [PART, ...]`: `debug`, `hash`, `konst`, `display`,
///   `error`, and `make_value` of the enum
/// - `integral = [INTEGRAL_CONFIGURATION]`
/// - `tree = NODE | [NODE | without = TRAITS, ...]`
/// - `error_msg = "words"` (root only; forwarded to the value type, whose
///   rejection it words as in [`integral`])
///
/// The bracketed `integral`
/// configuration accepts integral validation, friends, `without`, and as
/// overlays the features of [`integral`] except `konst` and `error`, and the storages `plain_storage` (the
/// default), `enum_storage`, and `niche_storage` (`unsafe` belongs on the
/// enum, above). It rejects `produce` and `tree`, and its storage is never
/// `NonZero`. The value type has no `Neg`,
/// since the complement of a set of flags is `!`, no `+`, `-`, `*`, `/`, or
/// `%` (nor their assignments), no conversions to `f32` or `f64`, no
/// exponent formats, and of the `core_*` groups only `core_bits`; its shifts
/// stay. Its own `without` has the last word for it, also about `display` and
/// `serde` from the enum. With `overlay = error` on the enum, the value type's
/// `FromStr` fails with `{Value}ParseError`; the enum's `FromStr` keeps `()`.
/// A value type is always `Clone` and `Copy`; `without` cannot remove them.
/// Pointer-sized conversions follow the target width, as with [`integral`].
/// The value type, its errors, and its parse error take the enum's
/// visibility. The variants' constants share the value type's namespace:
/// a variant named like a constant it gets (`BITS` with `core_bits`) is an
/// error, and with validation `cargo check` rejects a variant the nested
/// validation excludes.
///
/// `parse()` and Serde read text as `Display` writes it, `Read | Write | 0x8`.
/// Any other spacing is an error: `" Read "` and `"Read|Write"` are no flags.
///
/// The value type's `iter()` yields each flag, then the bits that no flag
/// accounts for. If the nested `domain` rejects those bits by themselves, it
/// leaves them out; `bits()` still has them.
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
/// - `overlay = konst` (the default) or `without = konst`, as in [`integral`].
///   `without = konst` allows runtime field validation but does not disable field fit proofs.
/// - `value_name = Ident` (default `{Type}Values`)
/// - `error_msg = "words"`: the rejection's words, as in [`integral`]
/// - `overlay = OVERLAY | [OVERLAY, ...]`: the features `debug`,
///   `equality`, and `konst` (on by default), `ordering`, `serde`, `non_zero`, and
///   `error` (off by default; `error` replaces the raw value in `try_make`'s
///   error with the enum `{Type}Error`, as in [`integral`]), and `unsafe`: the record vouches for its published domain, as in
///   [`integral`]. Its code has no other `unsafe`
/// - `without = PART | [PART, ...]`: a feature, one of its parts (such as
///   `hash`, as in [`integral`]), or `values_struct`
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
/// every field and the unclaimed bits. `overlay = non_zero` selects `NonZero`
/// storage once rustc proves that some typekin field excludes zero.
#[proc_macro_attribute]
pub fn packed(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand_hideable(
        attr,
        item,
        syn::parse2::<packed::maker::Cfg>,
        |attr, item: packed::maker::PackedItem| {
            packed::maker::ekran(Box::new(attr), item)
        },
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
/// `Serialize`, and friends.
///
/// - `String`: everything else below, including `capacity`, `into_bytes`,
///   `map`, `+`, and the checked edits (`try_push` … `try_pop`).
/// - `Box<str>` and `Arc<str>`: `try_from_str`, `FromStr`, `TryFrom<&str>`
///   and `TryFrom<String>` (with `FromStr`'s error where the text validates;
///   an unvalidated text has `From` instead), `Deserialize` (validated before
///   the owner is built, without Serde's `rc` feature), and a non-`const`
///   `Default`; no edits, no `capacity`, no `EMPTY`. An `Arc<str>` clone
///   shares the allocation, and its reads are not `const`.
/// - `&'static str`: `Copy`, `EMPTY`, and `try_make` `const` by default,
///   so `typekin::lit!` can build it (below); no `FromStr`, `try_from_str`, `TryFrom<&str>`,
///   `TryFrom<String>`, or `Deserialize` (the
///   input does not live for `'static`): `overlay = serde` generates
///   `Serialize` only.
///
/// What an owner cannot have is left out; asking for it
/// (`overlay = from_str`) is an error, and `konst` makes `const` only what the owner
/// can. By default, unvalidated `try_make` can move any owner. A
/// validated owned text may have to drop a rejected value, so construction
/// is not const on stable.
/// Where `try_make` is const, functions in the `domain` must be `const fn` and
/// `parsed` is an error. Use `without = konst` for runtime validation. A `typekin`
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
/// `domain_dsl()` gives the arguments that restrict the type, as written:
/// `len = 1..=8, domain = self::is_slug(_)`, or `domain = _` without any.
///
/// ```
/// use std::sync::Arc;
///
/// use typekin::prelude::*;
///
/// #[typekin::text(domain = {"draft", "final"})]
/// struct Stage(&'static str);
///
/// const DRAFT: Stage = typekin::lit!("draft" as Stage);
///
/// #[typekin::text(len = 1..=64, friend = Make for Stage)]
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
/// - `std = bool`
/// - `overlay = konst` (the default) or `without = konst`, as in
///   [`integral`]. With `without = konst`, `lit!` can't build the type.
/// - `domain = {"literal", ...}`, or your own functions joined by `&`:
///   `domain = self::is_slug(_) & self::is_free(_)`; `domain = _` is every
///   text, the same as no `domain`
/// - `len = RANGE`, `chars = MEMBERS`, `forbid = MEMBERS`,
///   `allow = MEMBERS`, and `case = lower | upper`: declarative constraints
/// - `parsed = Type`: the text parses as `Type` by `FromStr`
/// - `error_msg = "words"`: the rejection's words, as in [`integral`]
/// - `friend = Make for Type | [Make for Type, ...]`: other text types
/// - `mapped = Make for function(Type) | [Make for function(Type), ...]`: any
///   other type, whose text is always checked
/// - `overlay = OVERLAY | [OVERLAY, ...]`: the features `debug`, `display`,
///   `from_str`, `equality`, and `konst` (on by default), `serde`, `error`,
///   and `default_or_panic` (off by default), and `unsafe`: the text vouches for its
///   published domain, as in [`integral`], so that its targets can skip checks.
///   Its code has no other `unsafe`
/// - `without = PART | [PART, ...]`: a feature, one of its parts (`partial_eq`,
///   `eq`, `hash`, `serialize`, `deserialize`), or `clone`
/// - `tree = NODE | [NODE | without = TRAITS, ...]`
///
/// A `domain` of literals lists every value, so it excludes functions, the
/// declarative constraints, and `parsed`.
/// Both keys accept `Make` only. `of` panics on a rejected value and
/// `try_of` returns `try_make`'s error. Text compares with itself and
/// with `str` and `&str` on its right, so a `Rel` friend is an error. Set
/// `std = false` for an `alloc`-backed
/// generated API. `overlay = error` generates the zero-sized `{Type}Error`, with a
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
/// (escaped as `char::escape_debug` does). With `overlay = error`, `{Type}Error` is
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
///     overlay = error,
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
/// # Literals
///
/// `typekin::lit!("smc" as ChipName)` builds a `&'static str` text from a
/// constant and checks it at compile time, as it does for an [`integral`]
/// type. An invalid text fails the build (`ChipName: value rejected by len,
/// chars`). It works wherever `try_make` is `const`, so not with
/// `without = konst`. A `String`, `Box<str>`, or `Arc<str>` text is no constant:
/// use `try_from_str`.
///
/// ```
/// use typekin::lit;
/// use typekin::prelude::*;
///
/// #[typekin::text(len = 1..=8, chars = ascii_lowercase)]
/// struct ChipName(&'static str);
///
/// fn main() {
///     let chip = lit!("smc" as ChipName);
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
/// must implement; panics do not. With `overlay = error`, `{Type}Error::Parse`
/// carries the `FromStr` error. Functions still take `&str`. A `FromStr`
/// that is not deterministic is the consumer's problem: `parsed()` panics
/// with `typekin parsed text invariant violated` when the text it once
/// accepted no longer parses.
///
/// ```
/// use std::net::SocketAddr;
///
/// // `FromStr` is not const, so neither is the constructor.
/// #[typekin::text(
///     parsed = std::net::SocketAddr,
///     overlay = error,
///     without = konst,
/// )]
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
/// error names the one that rejects. With `overlay = error` and more than one
/// check, `{Type}Error` is an enum with a variant per function, named after it. The
/// Serde rejection names the function too, and appends the string, even
/// without `overlay = error`. Panics (`of`, `+`) keep one static message that lists every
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
/// // The functions are not const, so neither is the constructor.
/// #[typekin::text(
///     domain = self::is_short(_) & self::starts_with_a_letter(_),
///     overlay = error,
///     without = konst,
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
/// `friend = Make for Source`, where `Source` is a typekin text
/// type, converts through `Source::into_inner` and skips validation when
/// every literal of the source's `domain` is in the target's; otherwise it
/// validates. For a target with declarative constraints it skips them when
/// the source's `len` range and allowed characters lie within the
/// target's, or when every literal of the source's `domain` passes them;
/// `parsed` and functions are always checked. A source that does not
/// vouch for its domain is validated in full. `Self` is an error.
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
/// With functions in the `domain`, opt in with
/// `overlay = default_or_panic` (instead of the derive): `Default` runs them on `""` and **panics** when they
/// reject it. There is no `EMPTY`. Without functions that is an error:
/// typekin decides `""` at expansion there. Both `Default` impls are
/// `const` with the `nightly` feature (and
/// `#![feature(const_trait_impl, const_default)]`).
///
/// ```
/// use typekin::prelude::*;
///
/// const fn is_short(value: &str) -> bool {
///     return value.len() < 4;
/// }
///
/// #[typekin::text(domain = self::is_short(_), overlay = default_or_panic)]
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
/// - Every `mapped` type gets `Make`, which `of` needs; an entry may add
///   further capabilities, under names of your own.
/// - All other configuration arguments are optional.
///
/// # Configuration
///
/// - `value = Type`, `seal = Ident`, and `method = Ident`: the value type,
///   and the names of the seal trait and of its conversion method
/// - `mapped = SPEC | [SPEC, ...]`
/// - `scope = self | _ | [visibility] module_name`
///
/// `SPEC` is `[Capability + ... for] function(Type)`. There is no `friend`:
/// a `relation` has no domain to prove a value against.
/// Omitting `scope` emits the protocol in an anonymous `const` scope.
#[proc_macro_attribute]
pub fn friend(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand::<friendship::Cfg, Item>(attr, item, friendship::ekran);
}
