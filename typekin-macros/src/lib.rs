extern crate core;

use std::panic::UnwindSafe;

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

use crate::integral::profile::ProfileKind;
use crate::zmachinery::zz_lib::Named as _;
use crate::zmachinery::zz_values::F;
use crate::zmachinery::{
    zz_hide,
    zz_runner,
};

pub(crate) mod bitflag;
pub(crate) mod bytes;
pub(crate) mod domain;
pub(crate) mod duration;
pub(crate) mod friendship;
pub(crate) mod integral;
pub(crate) mod marker_tree;
pub(crate) mod packed;
pub(crate) mod text;
pub(crate) mod zmachinery;

#[cfg(test)]
mod ztests;

/// Generates a transparent primitive-integer newtype and its configured API.
///
/// # Inputs
///
/// - **Required item:** a tuple struct with exactly one primitive integer field.
///   Generic integral structs require that value field to be private.
/// - **Item attributes:** doc comments, lint attributes, and the `#[repr]`
///   and `#[derive]` typekin leaves to the item (below); any other attribute
///   is an error.
/// - All configuration arguments below are optional.
///
/// # Configuration
///
/// - `konst = none | stable | nightly`
/// - `valid = PATH | [PATH, ...]`, `domain = SET`, and `error = () | Name`.
///   `SET` combines ranges, rosters (`{1, 3}`), multiples (`mul(3)`), and
///   integer functions (`abs in ..=3`, `abs !in ..=3`, `count_ones in {1}`,
///   `is_power_of_two`) with `!`, `&`, `|`, and parentheses:
///   `domain = (1..12 | 87..) & !{10} & !mul(3)`.
/// - `refine = SET | [domain = SET, valid = PATH | [PATH, ...]]` beside
///   `domain`: the accepted domain, a subset of `domain` that validation
///   checks while other types see `domain`
/// - `friend = SPEC | [SPEC, ...]`, where `SPEC` is
///   `conversion(Source) -> CAPABILITY | [CAPABILITY, ...]`, or
///   `[typekin] _(Source) [via Type] -> ...`
/// - `with = FLAG | [FLAG, ...]` and `without = FLAG | [FLAG, ...]`
/// - `produce = CALLBACK(_) -> Type`: operators output `CALLBACK(raw)`, the
///   raw result, computed with the slot's arithmetic but never validated as
///   `Self` (a point's difference need not be a position); the target
///   validates. `produce = P`, the wrapper's primitive (`produce = f64`),
///   outputs the raw result itself
/// - `profile = PROFILE | [PROFILE, ...]`
/// - `facet = FACET | [FACET, ...]`
/// - `tree = NODE | [NODE | without = FLAGS, ...]`
/// - `hide_in = MODULE | none`
/// - `panic_at = anything | arithmetic | overflow | nothing`
/// - `enforcement = lax | invariant | strict`
/// - `unsafe_code = allow | deny`
/// - `storage = default | enum | narrow | niche | pattern`: what the private
///   value field holds (below)
/// - `round = half_away | floor | ceil`: how `Rescale` friends round
/// - `prove = OP | [OP, ...]`: operations that must be proven closed over the
///   domain, each an operator flag (`math_add`, `math_add(Rhs)`) or a
///   `core_int` method (`abs`)
/// - `lit_name = IDENT` and `lit_path = crate::PATH::Type` for the literal
///   macro
/// - `noun = "words"` and `message = "words"`: failure messages in your own
///   words (below)
///
/// `PROFILE` is `int`, `circular`, `delta`, `sequential`, `wrapping`, `point`,
/// `nominal`, `counter`, `limit`, or `saturating` ([`version`] is a macro of
/// its own only). A profile body accepts `with` and `without`. `FACET` is one
/// profile other than `nominal`, `counter`, and `limit`, with an optional body
/// that accepts `with`, `without`, `friend`, and `produce`. A facet slot whose
/// output is `Self` also gets its assignment operator (`+=` for a `math_add`
/// slot) while its facet has the `assign_*` flag on; facets inherit the
/// root's, and shift assignments stay wrapper-wide. Every binary operator has
/// its own assignment flag (`assign_xor` for `^=`), on by default and
/// independent of the operator's `math_*` flag. `TREE` uses the [`tree`] node
/// grammar, and a bracketed list also takes the tree's `without`. Its private
/// `MarkerTreeRoot` seal stays generated, while its nodes are re-exported
/// beside the annotated item.
///
/// By default, the item and its generated code live in a private module named
/// `__` plus the snake-cased type name (`hide_in = MODULE` picks the name) and
/// are re-exported at the call site, so the tuple constructor and a private
/// field stay unreachable even from the defining module. `hide_in = none`
/// disables this; a custom `_or_panic` requires it.
///
/// Every wrapper has `raw()`, under that name: its value as the primitive.
///
/// `panic_at` says what generated code may still panic on: `anything` (the
/// default), `arithmetic` (only Rust's division by zero and overflow),
/// `overflow` (only Rust's `overflow-checks`, off in release builds), or
/// `nothing`. Below `anything`, every operator returns
/// `Result<Output, Option<Raw>>`: `Err(Some(raw))` for a result that fails
/// validation, `Err(None)` when there is no result (`sequential` overflow;
/// division by zero and `MIN / -1` from `overflow`; any overflow at
/// `nothing`). Every operator result is validated; closure proofs are off.
/// Functions keep their signatures, so those that would have to panic are
/// left out: assignment operators, `of` for friends that can fail
/// (`try_of`, which every level has, returns `Result<Self, Raw>` for every
/// friend), `map` (`try_map` remains), and the `core_int`, `core_float`,
/// and `float_math` functions returning a validated `Self` (`checked_*` and
/// reads remain). `of` stays for `Within` friends (`via` friends included),
/// whose values are proven valid at compile time, and still constructs
/// without a runtime check.
/// `Sum` and `Product` collect into the operators' `Result`.
/// `default_or_panic` is an error, and so is `with = range` at
/// `panic_at = nothing`.
///
/// | `panic_at`   | Validation | `sequential` overflow | `/ 0`, `MIN / -1` | Overflow, shift ≥ BITS |
/// |--------------|------------|-----------------------|-------------------|------------------------|
/// | `anything`   | panics     | panics                | panics            | panics                 |
/// | `arithmetic` | `Err`      | `Err`                 | panics            | panics                 |
/// | `overflow`   | `Err`      | `Err`                 | `Err`             | panics                 |
/// | `nothing`    | `Err`      | `Err`                 | `Err`             | `Err`                  |
///
/// `enforcement` decides who checks a failure that panics, and when:
///
/// | Failure that panics                      | `lax`                        | `invariant`                  | `strict`                   |
/// |------------------------------------------|------------------------------|------------------------------|----------------------------|
/// | validation, `sequential` overflow        | typekin, debug builds only   | typekin, every build         | typekin, every build       |
/// | `/ 0`, `MIN / -1` (class A, §2.1)        | rustc, every build           | rustc, every build           | typekin first, every build |
/// | overflow, shift ≥ BITS (class B, §2.1)   | rustc, per `overflow-checks` | rustc, per `overflow-checks` | typekin first, every build |
///
/// Class A panics in every build; class B only with `overflow-checks`, which
/// release builds turn off. `invariant` is the default. `strict` tests every
/// precondition before the operation and panics with typekin's message
/// (`Ticket: arithmetic overflow`) instead of rustc's, so release builds do
/// not wrap. `lax` is the catch: in release builds its panicking paths do
/// not validate, so a value can lie outside its domain; a `lax` type
/// publishes no domain (it cannot be a `Within` or `typekin` friend source)
/// and gets neither enum storage nor `unsafe` code. A failure reported as
/// `Err` is always checked by typekin, in every build, so `lax` below
/// `panic_at = anything` is an error and `strict` there expands as
/// `invariant` does.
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
/// #[typekin::integral(domain = ..=100, enforcement = strict)]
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
/// is validation, `Arithmetic` below `panic_at = anything`) for `try_make`,
/// `try_map`, `try_of`, and operators below `anything`, and the zero-sized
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
/// `into_*` and `Into` cover every primitive that holds all values the
/// wrapper can hold: with a private field, the domain's bounds decide, so
/// `domain = 0..=9` on a `u128` converts into `u8`. `with = core_ascii` (a
/// `u8` only) forwards the ASCII methods: `is_ascii_digit`,
/// `eq_ignore_ascii_case`, `escape_ascii`, and the validated
/// `to_ascii_uppercase` and `to_ascii_lowercase`.
///
/// A wrapper with a `domain` publishes it as constants: `DOMAIN`, the
/// domain as written, and `MIN` and `MAX`, the smallest and the largest
/// valid value (per pointer width for `usize` and `isize`), built without a
/// runtime check. Typekin finds `MIN` and `MAX` at expansion, so beside
/// `valid` callbacks, or for a domain it cannot bound (`count_ones in {3}`,
/// a float domain admitting only NaN), the wrapper needs
/// `without = domain_consts`, which removes all three; without it,
/// expansion fails, as it does for `FIRST`. Under `with = rt` the same
/// constants also implement `typekin::rt::Bounded`, for code generic over
/// wrappers.
///
/// ```
/// #[typekin::integral(domain = 1..=10 | 20..=30)]
/// struct Retries(u8);
///
/// assert_eq!(Retries::MIN.raw(), 1);
/// assert_eq!(Retries::MAX.raw(), 30);
/// assert_eq!(Retries::DOMAIN, "1..=10 | 20..=30");
/// ```
///
/// Where the domain (`refine`, if written) is one interval at every pointer
/// width, the wrapper also gets the clamping constructors:
/// `make_clamped(raw) -> Self`, the valid value nearest to `raw`, and
/// `from_f64_clamped(f64) -> Option<Self>`, which rounds half away from
/// zero first and returns `None` only for NaN (the infinities clamp to the
/// ends). Both build without a runtime check and are const like `next`
/// (`konst_value`). A domain with holes, `valid` callbacks, no domain, the
/// `nominal` and circular profiles, and bitflag value types (unless they
/// ask) get neither; `without = fn_make_clamped` or
/// `without = fn_from_f64_clamped` removes one, and asking for one where it
/// cannot be generated is an error.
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
/// `FLAG` is an integral generation, operation, friendship, storage, or
/// `konst_*` flag. `Math` expands to `Make` and `Bit` for integral friends,
/// and `Bit` implies `Make`; that `Make` validates the friend's value:
/// `of(friend)` panics on an invalid one and `try_of(friend)` returns it
/// (`Result<Self, Raw>`, or `error = Name`), at every `panic_at` level.
/// Where the wrapper compares with its primitive (`self_friend_rel`, on by
/// default, or a `Rel` friend declared for the primitive), the primitive also
/// compares with the wrapper: `len > limit` as well as `limit < len`.
///
/// A non-generic wrapper derives its same-type `PartialEq`, so its constants
/// match as patterns (`match status { TIMEOUT => .., _ => .. }`); its other
/// comparisons stay friend impls. Generic wrappers, whose derive would bound
/// their parameters, and `Wrapping` storage under a const `==` compare with
/// themselves through a handwritten impl and do not match constants.
///
/// `_(Source) -> Within` constructs without validation once rustc has
/// proven at compile time that every value of `Source` (an integral wrapper,
/// a bitflag value type, or a primitive integer) lies in the domain; a
/// failed proof is a compile error naming a counterexample. `Within` implies
/// `Make`, converts through the source's raw value, and takes no explicit
/// conversion. Sources publish what the proof reads (`WITHIN_RAW`,
/// `WITHIN_FORM`, `WITHIN_NO_FORM`, `WITHIN_TABLE`, `WITHIN_LAX`, and
/// `within_read`, documented on each type) unless `without = within_source`;
/// generic targets prove where they are instantiated, so `cargo build`
/// reports their failures.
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
/// that `Source` is a typekin wrapper with a published domain. Construction
/// from it validates only what that domain does not already imply: each
/// conjunct of the target's validation is skipped where rustc proves the
/// source's domain implies it, so partial overlap is fine. `Within` is the
/// case where nothing is left. The source's domain is trusted: a source
/// value that user `unsafe` code built outside its domain is not checked
/// again (and is undefined behavior under `unsafe_code = allow`).
/// Primitive and `lax` sources are errors.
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
/// and below `panic_at = anything` the friend keeps `of`. `typekin` and
/// `Rescale` friends take `via` too (`typekin _(Reading) via Small -> Make`).
/// Whatever the conversion returns is trusted as a valid `Type`, as every
/// `Within` source is; `via` beside an explicit conversion, on a primitive
/// friend, without `Within`, `Rescale`, or `typekin`, in facets, and outside
/// integral targets is an error.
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
///     panic_at = arithmetic,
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
/// expansion), a typekin wrapper's API domain from the constants it
/// publishes for `Within` (proven by rustc, which reports a source with
/// holes, a single value, or `lax` as a compile error), and the target's
/// domain, or its raw type without one. The value rounds half away from
/// zero, or as `round = floor | ceil` says for all `Rescale` friends of the
/// type, computed exactly in 128 bits (a 256-bit product where a span
/// exceeds 64 bits), so `u64` and `u128` sources never overflow. The result
/// is built without a runtime check, behind a `debug_assert!`. `Rescale`
/// grants no `Make` (`of` would cast, not scale), converts through the
/// source's raw value (no explicit conversion), takes `via`, and keeps
/// `rescale` below `panic_at = anything`. A target with `refine` (whose
/// scale would change as `refine` widens), `valid` callbacks, or holes, a
/// float source or target, and facets reject it.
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
/// needs written evidence for the operation and runs when each domain has
/// at most 8 intervals at every width; `with = max_proof_budget` raises that
/// to 16, `without = proven` turns proofs off. `prove = [..]` lists
/// operations that must be proven (and raises the budget to 16 too) and
/// fails expansion with a counterexample otherwise.
/// Below `panic_at = anything` and under `lax` nothing is proven.
///
/// `refine` narrows what a type accepts without changing what other types
/// see. `domain` stays the API domain: what `Within` targets and `typekin`
/// friends prove against, the bounds `into_*` conversions follow, what
/// `prove` checks, and what the "Cannot fail validation" doc lines promise.
/// `refine` is the accepted domain, which must lie in `domain` at every
/// pointer width (expansion fails with a counterexample otherwise): every
/// ingress and operation result validates against it, failure messages name
/// it (`Pct: value not in ..=63`), and proofs, `FIRST`, `next`, and storage
/// follow it. `valid` callbacks run beside both. The catch, the consumer's
/// decision: values `domain` admits but `refine` rejects are no longer
/// accepted (`try_make` returns `Err`, `of` panics, deserializing fails), and
/// because storage follows `refine`, narrowing it can change layout
/// (`size_of::<Option<T>>()` once `refine` excludes zero). Floats, facets,
/// `text`, and `packed` reject `refine`; bitflag's `integral = [..]` takes
/// it.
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
/// The list form `refine = [domain = SET, valid = PATH]` adds callbacks
/// that only the accepted domain runs, after `valid`'s; its `SET` defaults
/// to `domain`. Other types still see `domain` without them, so `Within`
/// targets keep proving the type, which a root `valid` would prevent. As a
/// root `valid` does, they block proofs, `FIRST`, `MIN`, and `MAX`, and
/// failure messages name them (`Prime: value not in ..=50 or rejected by
/// is_prime`). `SET` may reach outside `domain` where the callbacks reject
/// every value there: `cargo check` evaluates a constant that calls them
/// on each such value (at most 65536 per pointer width, else expansion
/// fails) and fails with the first they accept
/// (`Prime: refine not within domain: value not in 2..=100 accepted by
/// is_odd: 1`). Those callbacks must then be `const fn` whatever `konst`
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
///     refine = [domain = ..=50, valid = is_prime],
///     without = domain_consts,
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
/// (`with = non_zero` adds that constraint, `without = non_zero` keeps the
/// primitive), and `Wrapping` under the `wrapping` profile. Without a
/// `storage` key, a private validated field whose domain hull holds at most
/// 256 values at every pointer width, narrower than the raw type, is stored
/// as a generated `__{Type}Storage` enum, so rustc knows the range;
/// `size_of` is unchanged. Under `unsafe_code = deny` or `lax` that default
/// is off. `storage` chooses instead:
///
/// - `storage = default`: the primitive, or `NonZero` for a domain without
///   zero; never an enum.
/// - `storage = enum`: the enum, also under `unsafe_code = deny` and `lax`,
///   up to 4096 values.
/// - `storage = narrow`: the narrowest primitive of the same signedness that
///   holds the hull, which changes `size_of`.
/// - `storage = niche` and `storage = pattern` (below).
///
/// `raw()` always returns the declared primitive. `AsRef<raw>` exists on
/// primitive storage, and on `NonZero` storage only under
/// `unsafe_code = allow`; an explicit `with = as_ref_` beside any other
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
///   their nested `integral = [storage = niche]`; `Wrapping` storage
///   rejects it.
/// - `storage = pattern`: the field is
///   `core::pat::pattern_type!(raw is lo..=hi)` over the domain's hull (one
///   hull at every pointer width, narrower than the raw type, any size), so
///   rustc and LLVM know the range with no decoding, and every value past
///   the hull is a niche (`Option<Option<W>>` keeps the size too). Pattern
///   types are an incomplete nightly feature: the crate declaring the type
///   needs `#![feature(pattern_types)]`, which typekin cannot enable. Writes
///   and reads `transmute` (U6): it needs `unsafe_code = allow` (so not
///   `lax`), writes after validation test the hull only in debug builds,
///   and bitflag value types reject it. A pattern type implements no
///   `PartialEq` and rustc cannot yet derive `Clone` over one, so typekin
///   writes `Clone` and `==` itself: constants of the type do not match as
///   patterns.
///
/// The catch of both: the stored bits are no longer the value. A
/// `#[repr(transparent)]` wrapper read through FFI, `transmute` or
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
/// `unsafe_code = allow` is the default for integers: generated code uses
/// `unsafe` where it rests on a validation that has run or a proof, telling
/// LLVM the domain (`assert_unchecked` on reads, `NonZero::new_unchecked`,
/// `unchecked_add` for proven operations, `transmute` into enum and pattern
/// storage), and to borrow the raw value out of `NonZero` storage (a
/// pointer cast).
/// Each such fact is `debug_assert!`ed first. The catch: a value outside
/// its domain, which only user `unsafe` code (`transmute`, FFI) can build,
/// is undefined behavior at its first read or construction, not merely an
/// invalid value. `unsafe_code = deny` restores fully safe output. `lax`
/// defaults to `deny`, and `allow` beside it is an error; floats, facets,
/// and text reject the key. rustc does not lint `unsafe` from an external
/// proc macro, so `#![forbid(unsafe_code)]` crates still compile.
///
/// `without = fn_NAME` removes one generated function that forwards to
/// `core` (`fn_count_ones`, `fn_checked_add`), so the caller can define their
/// own; it is accepted only in `without`, and naming a function the type does
/// not generate is an error. A profile body may remove functions too; a facet
/// may not.
///
/// The item and its field take doc comments and lint attributes (`allow`,
/// `expect`, `warn`, `deny`, `forbid`). `#[repr(..)]` and `#[derive]` of
/// `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, or
/// `Hash` replace typekin's own, so they need its flag off
/// (`without = [clone, copy, repr]` beside `#[derive(Copy, Clone)]`).
/// Every other attribute, another macro's included, is an error: typekin
/// cannot see what it would make of the type, and a derived constructor
/// (`Deserialize`) would skip validation. rustc hands typekin every
/// attribute below its own, so the check sees them all.
///
/// `#[derive(Default)]` written below the attribute is consumed: typekin
/// generates `Default` itself as the primitive's default (`0`), built without
/// a runtime check and without bounds on generic parameters. It is accepted
/// when the domain admits zero at every pointer width and there are no
/// `valid` callbacks; otherwise it is an error. With callbacks, opt in with
/// `with = default_or_panic` (instead of the derive): `Default` validates
/// zero at runtime and **panics** when validation rejects it. Without
/// callbacks, or below `panic_at = anything`, the flag is an error. Both are
/// a `const impl` under `konst = nightly` or `with = konst_default`, like the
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
/// #[typekin::integral(valid = is_small, with = default_or_panic)]
/// struct Small(u8);
///
/// fn main() {
///     assert_eq!(Digit::default().raw(), 0);
///     assert_eq!(Small::default().raw(), 0);
/// }
/// ```
///
/// Signed integers implement `Neg` following the profile's arithmetic;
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
/// An explicit empty capability list adds no capabilities. Any supplied
/// callback is still checked as `fn(Source) -> Primitive` without being called.
/// Const friendship and const facet operators also require a const callback.
///
/// Incorrect input and output types are rejected:
///
/// ```compile_fail
/// struct Source;
/// fn convert(_: u16) -> u32 { 0 }
/// #[typekin::integral(konst = none, friend = convert(Source) -> [])]
/// struct Value(u32);
/// # fn main() {}
/// ```
///
/// ```compile_fail
/// struct Source;
/// fn convert(_: Source) -> u16 { 0 }
/// #[typekin::integral(konst = none, friend = convert(Source) -> [])]
/// struct Value(u32);
/// # fn main() {}
/// ```
///
/// Const friendship also rejects a non-const callback:
///
/// ```compile_fail
/// #![feature(const_trait_impl)]
/// struct Source;
/// fn convert(_: Source) -> u32 { 0 }
/// #[typekin::integral(
///     konst = none,
///     with = konst_friendship,
///     friend = convert(Source) -> [],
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
/// - `profile` and facets take only `int` and `point`.
/// - `prove` is rejected, and so are the integer-only flags (`proven`,
///   `non_zero`, `range`, `core_int`, `core_ascii`, `bit_access`, the bitwise
///   operators, binary/octal/hex formatting), and `storage` other than
///   `default`.
/// - `domain` uses float constants (`0.0..=1.0 & !{0.5} & is_finite`).
///   Ranges, rosters, and multiples reject NaN; their complements (`!{0.5}`)
///   admit it. A domain that rejects NaN makes the type NaN-free: it then gets
///   `Eq`, `Ord`, and `Hash` when its value field is private. Other
///   types have none of them, and asking for them is an error.
/// - `math = core | std | nightly` selects where `floor`, `sqrt`, … come from
///   in domains and the `float_math` API: `std` uses inherent methods,
///   `nightly` uses `core::fNN::math` (no_std, `#![feature(core_float_math)]`).
/// - `Math` friends grant `Make` and arithmetic only; `Bit`, `Within`,
///   `Rescale`, and `typekin` friends are rejected, and so is `unsafe_code`:
///   float code has no `unsafe` form.
/// - Floats add `Neg`, `LowerExp`/`UpperExp`, `Sum`/`Product` (one validation
///   per call), `core_float` methods, and exact float-to-integer `try_into_*`.
/// - `without = fn_NAME` removes one `core_float` or `float_math` function
///   (`fn_round_ties_even`, `fn_is_nan`), as for integers.
/// - `#[derive(Default)]` and `with = default_or_panic` build `+0.0`, as
///   integers build `0`.
/// - `MIN` and `MAX` are the smallest and the largest valid number: the
///   value next to an exclusive bound (`0.0..1.0` has
///   `MAX == 1.0_f64.next_down()`), an infinity at an unbounded end, `+0.0`
///   where both zeros are valid, never NaN. Domains with a function lens or
///   `mul`, and `is_nan` alone, get only `DOMAIN`.
/// - `make_clamped` clamps into a domain that is one interval of numbers,
///   NaN excluded (`0.0..1.0` clamps `1.0` to `MAX`), and **panics** on NaN,
///   which has no nearest value, with the message `of` gives; below
///   `panic_at = anything` it is left out. There is no `from_f64_clamped`.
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
/// A NaN-free domain is totally ordered:
///
/// ```
/// #[typekin::float(konst = none, domain = 0.0..=1.0)]
/// struct Unit(f64);
///
/// assert!(Unit::try_make(f64::NAN).is_err());
/// let half = Unit::try_make(0.5).unwrap();
/// let zero = Unit::try_make(0.0).unwrap();
/// assert_eq!(half.max(zero), half);
/// assert_eq!(Unit::try_make(-0.0).unwrap(), zero);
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
/// #[typekin::float(konst = none, domain = !is_nan, with = ord)]
/// pub struct Exposed(pub f64);
/// # fn main() {}
/// ```
#[proc_macro_attribute]
pub fn float(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let parser = |attr: proc_macro2::TokenStream| {
        return integral::cfg::Cfg::parse_float.parse2(attr);
    };

    return expand_hideable(attr, item, parser, |attr, item: ItemStruct| {
        integral::maker::ekran(Box::new(attr), item)
    });
}

/// Generates an integral newtype with the fixed `circular` profile.
///
/// Equivalent to `#[typekin::integral(profile = circular, ...)]`: it takes the
/// item and every configuration argument of [`integral`] except `profile`.
#[proc_macro_attribute]
pub fn circular(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return profiled_integral(ProfileKind::Circular, attr, item);
}

/// Generates an integral newtype with the fixed `delta` profile.
///
/// Equivalent to `#[typekin::integral(profile = delta, ...)]`: it takes the
/// item and every configuration argument of [`integral`] except `profile`.
#[proc_macro_attribute]
pub fn delta(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return profiled_integral(ProfileKind::Delta, attr, item);
}

/// Generates an integral newtype with the fixed `sequential` profile.
///
/// Equivalent to `#[typekin::integral(profile = sequential, ...)]`: it takes
/// the item and every configuration argument of [`integral`] except `profile`.
#[proc_macro_attribute]
pub fn sequential(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return profiled_integral(ProfileKind::Sequential, attr, item);
}

/// Generates an integral newtype with the fixed `wrapping` profile.
///
/// Equivalent to `#[typekin::integral(profile = wrapping, ...)]`: it takes the
/// item and every configuration argument of [`integral`] except `profile`.
#[proc_macro_attribute]
pub fn wrapping(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return profiled_integral(ProfileKind::Wrapping, attr, item);
}

/// Generates an integral or float newtype with the fixed `point` profile.
///
/// Equivalent to `#[typekin::integral(profile = point, ...)]`, or on an
/// `f32`/`f64` field to `#[typekin::float(profile = point, ...)]`: it takes
/// the item and every configuration argument of [`integral`] (of [`float`] for
/// a float field) except `profile`.
///
/// Float points also omit `Neg`, `Sum`, `Product`, and the
/// `core_float`/`float_math` methods.
#[proc_macro_attribute]
pub fn point(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return profiled_integral(ProfileKind::Point, attr, item);
}

/// Generates an integral newtype with the fixed `nominal` profile: a value
/// that is only told apart from others, such as an identifier, a port, or a
/// header field.
///
/// Equivalent to `#[typekin::integral(profile = nominal, ...)]`: it takes the
/// item and every configuration argument of [`integral`] except `profile`.
///
/// A nominal value keeps construction, `raw()`, `Eq`, `Hash`, `Debug`, `Copy`,
/// and `Clone`, and drops every operator, linear ordering, conversion, radix
/// formatting, `AsRef`, `FromStr`, `map`, and its `Within` source constants.
/// Like `point` it selects no arithmetic, so `profile = [circular, nominal]`
/// keeps circular arithmetic and `precedes` for the operators `with`
/// re-enables.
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
    return profiled_integral(ProfileKind::Nominal, attr, item);
}

/// Generates an integral newtype with the fixed `counter` profile: a value
/// that only ever steps by one, such as an identifier, a generation, or a
/// revision.
///
/// Equivalent to `#[typekin::integral(profile = counter, ...)]`: it takes the
/// item and every configuration argument of [`integral`] except `profile`.
///
/// A counter keeps linear ordering and adds `FIRST`, the lowest valid value,
/// `next()`, `saturating_next()`, and `checked_next()`. It drops every
/// operator, comparison with the primitive, and the `core_int` methods, like
/// `sequential` without `+`, `-`, and `Neg`. `next()` is `self + 1` with
/// checked arithmetic: past the maximum or the domain it panics, and below
/// `panic_at = anything` it returns `Result<Self, Option<Raw>>` as the
/// operators do. `saturating_next()` returns `self` where `next()` would fail,
/// and `checked_next()` returns `None` there, at every `panic_at` level; it
/// never panics.
///
/// The four are the flags `first`, `fn_next`, `fn_saturating_next`, and
/// `fn_checked_next`, which other linear profiles take too. `FIRST` is found
/// at expansion, so `valid` callbacks need `without = first`.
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
    return profiled_integral(ProfileKind::Counter, attr, item);
}

/// Generates an integral newtype with the fixed `limit` profile: a bound that
/// other values are checked against, such as a capacity, a maximum length, or
/// a retry budget.
///
/// Equivalent to `#[typekin::integral(profile = limit, ...)]`: it takes the
/// item and every configuration argument of [`integral`] except `profile`.
///
/// A limit keeps linear ordering, comparison with its primitive on either
/// side (`len > limit`), and the lossless conversions (`into_*`, `Into`). It
/// drops every operator, so no `limit * 2` can leave the domain at run time,
/// and `Neg`, the `core_int` methods, and the fallible conversions
/// (`try_into_*`, `TryInto`; `with = [try_into, fn_conv_try_into_lossy]`
/// restores them). Like `point` it selects no arithmetic, so operators that
/// `with` re-enables follow the profile before it.
///
/// ```
/// #[typekin::limit(domain = 1..=65535)]
/// struct PayloadLimit(usize);
///
/// let limit = PayloadLimit::try_make(1024).unwrap();
/// let len = 2048usize;
/// assert!(len > limit);
/// assert!(limit == 1024usize);
/// assert_eq!(limit.into_u64(), 1024);
/// ```
#[proc_macro_attribute]
pub fn limit(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return profiled_integral(ProfileKind::Limit, attr, item);
}

/// Generates an integral newtype with the fixed `saturating` profile: a
/// quantity whose arithmetic stops at the ends of its domain, such as a
/// volume, a brightness, or a health bar.
///
/// Equivalent to `#[typekin::integral(profile = saturating, ...)]`: it takes
/// the item and every configuration argument of [`integral`] except
/// `profile`.
///
/// `+`, `-`, `*`, `/`, their assignments, and signed `Neg` saturate at the
/// bounds of the accepted domain (`refine` where given), not the primitive's:
/// the primitive's `saturating_*` result clamped into the domain, which is
/// the exact result clamped. No result fails validation, at every `panic_at`
/// level, so only division by zero can fail, as division does; a domain
/// without zero leaves no check. The domain must be one interval at every
/// pointer width, without `valid` callbacks. `%` and the bitwise operators
/// have no saturating form: requesting one is an error. The `checked_*`
/// forms keep `core`'s meaning: `None` on overflow or an invalid result.
///
/// ```
/// #[typekin::saturating(domain = 1..=100)]
/// struct Volume(u8);
///
/// let loud = Volume::try_make(90).unwrap();
/// let quiet = Volume::try_make(5).unwrap();
/// let step = Volume::try_make(20).unwrap();
/// assert_eq!(loud + step, Volume::MAX);
/// assert_eq!(quiet - Volume::try_make(10).unwrap(), Volume::MIN);
/// assert_eq!((quiet + step).raw(), 25);
/// assert_eq!(loud.checked_add(step), None);
/// ```
#[proc_macro_attribute]
pub fn saturating(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return profiled_integral(ProfileKind::Saturating, attr, item);
}

/// Generates an integral newtype with the fixed `version` profile: a format
/// or protocol version, which every raw value is, and the versions this build
/// reads.
///
/// It takes the item, an unsigned integer field, and every configuration
/// argument of [`integral`] except `profile` and those that would validate,
/// compute, or panic: `domain`, `refine`, `valid`, `facet`, `produce`,
/// `prove`, `panic_at`, `enforcement`, and `message`, the operator and
/// `core_int` flags, the counter flags, `non_zero`, and `Math` or `Bit`
/// friends are errors. Two keys are its own and required:
///
/// - `supported = SET`: the versions this build reads, in the `domain`
///   language (per pointer width for `usize`). It validates nothing: every raw
///   value constructs and deserializes, so a reader can report the version it
///   found or fall back.
/// - `current = VALUE`: the version this build writes. Expansion fails unless
///   it lies in `supported` at every pointer width.
///
/// A version keeps what a [`nominal`] value keeps (construction, `raw()`,
/// `Eq`, `Hash`, `Debug`, `Copy`, `Clone`) and adds linear ordering, so
/// versions compare; it has no operators and never steps. It adds:
///
/// - `CURRENT`, the version this build writes, and `SUPPORTED`, the
///   supported set as written;
/// - `is_supported(self) -> bool` and
///   `require_supported(self) -> Result<Self, {Type}Unsupported>`, both const
///   like `try_make`. The error carries the raw version found (`.0`) and has
///   `message()`, `Display`, and `core::error::Error`:
///   `FormatVersion: version not in 1..=2: 7`. `error = Name` names it;
///   `noun = "words"` replaces the type's name in its message.
///
/// ```
/// #[typekin::version(supported = 1..=2, current = 2, with = display)]
/// struct FormatVersion(u16);
///
/// let found = FormatVersion::make(7);
/// assert!(FormatVersion::CURRENT.is_supported());
/// assert!(FormatVersion::make(1) < FormatVersion::CURRENT);
/// let error = found.require_supported().unwrap_err();
/// assert_eq!(error.0, 7);
/// assert_eq!(error.message(), "FormatVersion: version not in 1..=2");
/// assert_eq!(error.to_string(), "FormatVersion: version not in 1..=2: 7");
/// assert_eq!(FormatVersion::SUPPORTED, "1..=2");
/// ```
#[proc_macro_attribute]
pub fn version(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return profiled_integral(ProfileKind::Version, attr, item);
}

/// Generates a sealed hierarchy of marker traits and zero-sized leaf structs.
///
/// # Inputs
///
/// - **Required item:** a non-generic, safe, empty trait without supertraits.
///   It is the root seal.
/// - **Required attribute:** one or more marker nodes.
/// - **Optional attribute:** `without = FLAG | [FLAG, ...]`, anywhere among the
///   nodes.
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

/// Generates a unit-variant bitflag enum and its `{Enum}Value` wrapper.
///
/// # Inputs
///
/// - **Required item:** a non-generic enum with only unit variants.
/// - **Item attributes:** doc comments and lint attributes on the enum and
///   its variants; the enum may also derive `Clone`, `Copy`, `Debug`, or
///   `Hash` beside `without = clone`, `copy`, `debug`, or `hash`. Any other
///   attribute is an error, as in [`integral`].
/// - **Required argument:** `repr = TYPE`, the enum's numeric
///   representation; typekin writes the enum's `#[repr(TYPE)]`, so the enum
///   carries no `#[repr(..)]` of its own.
/// - All other configuration arguments are optional.
///
/// # Configuration
///
/// - `konst = none | stable | nightly`
/// - `value_name = Ident` (default `{Enum}Value`)
/// - `serde = auto | name | value`: `Serialize` and `Deserialize` for the
///   enum and the value type, as names, hexadecimal unknown bits included,
///   for human-readable formats and the raw value otherwise (`auto`), always
///   names (`name`), or always the raw value (`value`)
/// - `friend = SPEC | [SPEC, ...]`
/// - `with = FLAG | [FLAG, ...]` and `without = FLAG | [FLAG, ...]`
/// - `integral = [INTEGRAL_CONFIGURATION]`
/// - `tree = NODE | [NODE | without = FLAGS, ...]`
/// - `hide_in = MODULE | none` (root only; hides the enum and value type)
/// - `enforcement = lax | invariant | strict`, `unsafe_code = allow | deny`,
///   `noun = "words"`, and `message = "words"` (root only; forwarded to the
///   value type, whose failure messages they word as in [`integral`])
///
/// `SPEC` uses the friend conversion grammar. The bracketed `integral`
/// configuration accepts default-profile integral validation (`refine`
/// included), friend, flag, and accessor settings; it rejects `profile`,
/// `facet`, `produce`, `tree`, nonzero storage, and `math_neg`: the value
/// type has no `Neg`, since the complement of a set of flags is `!`. Its
/// `storage` is `default` unless `storage = enum` or `storage = niche` asks
/// otherwise; `narrow` and `pattern` are errors. Its `error = Name` names
/// the value type's error enum, and the value type's `FromStr` fails with
/// `{Value}ParseError`; the enum's `FromStr` keeps `()`.
/// Pointer-sized conversions follow the target width, as with [`integral`].
/// The value type publishes `MIN`, `MAX`, and `DOMAIN` only with
/// `with = domain_consts` in `integral = [..]`, since the variants'
/// constants share their namespace; a variant of one of those names is
/// then an error.
#[proc_macro_attribute]
pub fn bitflag(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand_hideable(
        attr,
        item,
        syn::parse2::<bitflag::Cfg>,
        |attr, item: ItemEnum| bitflag::ekran(Box::new(attr), item),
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
/// - `konst = none | stable | nightly`
/// - `hide_in = MODULE | none`
/// - `value_name = Ident` (default `{Type}Values`)
/// - `error = () | Name`: `Name` replaces the raw value in `try_make`'s error
///   with a generated enum, as in [`integral`]
/// - `noun = "words"` and `message = "words"`: the failure messages' words,
///   as in [`integral`]
/// - `with = FLAG | [FLAG, ...]` and `without = FLAG | [FLAG, ...]`: `debug`,
///   `eq`, `hash`, and `values_struct` (on by default), `non_zero`, `ord`, and
///   `serde` (off by default)
///
/// A field is `bool` (one bit), a fixed-width primitive integer (exactly its
/// width), or a typekin integer type (an integral wrapper, a bitflag value
/// type, or another packed record) whose every value fits its window, which
/// rustc proves at compile time. Windows may not overlap; unclaimed bits are
/// always zero.
///
/// The record gets `make` from the generated values struct, `fields` back
/// to it, a getter and a `with_{field}` setter per field, and the integral
/// core: `raw`, `try_make`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, and
/// optionally `Ord` and Serde. `make` and the setters never validate; raw
/// ingress (`try_make`, deserialization) checks every field and the unclaimed
/// bits. `with = non_zero` selects `NonZero` storage once rustc proves that
/// some field excludes zero.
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
/// as a string. Use `text` for open-ended strings checked by rules (`valid`),
/// not as a stringly-typed enum.
///
/// # Inputs
///
/// - **Required item:** a non-generic tuple struct with exactly one field of
///   one of the owners below, written unqualified: `String`, `Box<str>`,
///   `Arc<str>` (in scope from `std::sync` or `alloc::sync`), or
///   `&'static str`.
/// - **Item attributes:** as in [`integral`]; the item may write
///   `#[repr(..)]` and derive `Clone` (a `&'static str` text also `Copy`),
///   `Debug`, or `Hash` beside `without = repr`, `clone`, `debug`, or
///   `hash`. The comparisons are always typekin's.
/// - All configuration arguments are optional.
///
/// # Owners
///
/// The field type decides what the text holds and what it can do. Every
/// owner validates the same way and has `try_make(owner)`, `into_inner`,
/// `raw` (`&str`, or a `&'static str` text's `&'static str`), `as_str`,
/// `as_bytes`, `len`, `is_empty`, `Deref<Target = str>`, `AsRef<str>`,
/// `Borrow<str>`, `Display`, `Debug`, `Eq`, `Ord`, `Hash`, `Clone`, Serde's
/// `Serialize`, friends, and the literal macro.
///
/// - `String`: everything else below, including `capacity`, `into_bytes`,
///   `map`, `+`, and the checked edits (`try_push` … `try_pop`).
/// - `Box<str>` and `Arc<str>`: `try_from_str`, `FromStr`, `Deserialize`
///   (through a `String`, without Serde's `rc` feature), and a non-`const`
///   `Default`; no edits, no `capacity`, no `EMPTY`. An `Arc<str>` clone
///   shares the allocation, and its reads are not `const`.
/// - `&'static str`: `Copy`, `EMPTY`, and `try_make` `const` on stable
///   (`konst_try_make`, on under `konst = stable`), so the literal macro
///   yields a constant; no `FromStr`, `try_from_str`, or `Deserialize` (the
///   input does not live for `'static`): `with = serde` generates
///   `Serialize` only.
///
/// What an owner cannot have is off by default; asking for it (`with =
/// from_str`, a `konst_*` it cannot make `const`) is an error. Typekin never
/// drops `const` because of what validation calls: a `&'static str` text's
/// `valid` callbacks must be `const fn`s (or `without = konst_try_make`),
/// and `parsed` beside its `const` `try_make` is an error. A `typekin`
/// friend converts the source's value to the target's owner: moved for the
/// same owner, else copied or converted by `From`; a `&'static str` target
/// of an owned source fails to compile.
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
/// - `std = bool` and `konst = none | stable | nightly`
/// - `valid = CALLBACK | [CALLBACK, ...]` or `domain = {"literal", ...}`,
///   where `CALLBACK` is `PATH` or `PATH -> Reason`
/// - `len = RANGE`, `chars = MEMBERS`, `forbid = MEMBERS`,
///   `allow = MEMBERS`, and `case = lower | upper`: declarative constraints
/// - `parsed = Type`: the text parses as `Type` by `FromStr`
/// - `error = () | Name`
/// - `noun = "words"` and `message = "words"`: the failure messages' words,
///   as in [`integral`]
/// - `friend = SPEC | [SPEC, ...]`
/// - `enforcement = lax | invariant | strict`
/// - `with = FLAG | [FLAG, ...]` and `without = FLAG | [FLAG, ...]`
/// - `tree = NODE | [NODE | without = FLAGS, ...]`
/// - `hide_in = MODULE | none`
/// - `lit_name = IDENT` and `lit_path = crate::PATH::Type` for the literal
///   macro (below)
///
/// `valid` and `domain` are mutually exclusive, and `domain`, which lists
/// every value, excludes the declarative constraints and `parsed` too.
/// Text friends accept `Make` only; `Make` needs a conversion callback or
/// the `typekin` marker. `of` panics on a rejected friend value and
/// `try_of` returns `try_make`'s error. Text always compares with itself,
/// so a `Rel` friend is an error. Set `std = false` for an `alloc`-backed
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
/// repeat another. They combine with each other and with `valid` (all must
/// hold): the length first, then the characters in one pass over the bytes
/// (a 128-bit table for ASCII; characters above ASCII are decoded only where
/// a member lies above ASCII), then `parsed`, then the callbacks. A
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
/// an inline `const` block instead, which only a build evaluates. `valid`
/// callbacks leave it off: `with = lit_macro` turns it on, and each callback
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
/// carries the `FromStr` error. Callbacks still take `&str`. A `FromStr`
/// that is not deterministic is the consumer's problem: `parsed()` panics
/// with `typekin parsed text invariant violated` when the text it once
/// accepted no longer parses, and so it can under `enforcement = lax` in a
/// release build.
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
/// A callback is `fn(&str) -> bool`, or with `PATH -> Reason` a
/// `fn(&str) -> Result<(), Reason>` whose `Reason: Display` says why:
/// typekin cannot see a callback's signature, so the reason type is written
/// in the configuration, the same for every such callback of a type. With
/// `error = Name`, `Name` is then an enum that carries the reason,
/// `Rejected(Reason)`, beside `Invalid` for a `bool` callback's rejection,
/// and `Display` appends it: `Username: value rejected by check: contains
/// §, which is not allowed`. Such an error is as large as the reason and
/// implements only `Debug`, `Display`, and `core::error::Error`. Every
/// fallible result carries it (`try_make`, `try_push`, …), and the Serde
/// rejection appends the string, then the reason, even with `error = ()`.
/// Panics (`of`, `+`) keep the static message without the reason.
///
/// ```
/// struct NameReason(char);
///
/// impl core::fmt::Display for NameReason {
///     fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
///         return write!(formatter, "contains {}, which is not allowed", self.0);
///     }
/// }
///
/// fn check(value: &str) -> Result<(), NameReason> {
///     return match value.chars().find(|it| !it.is_ascii_alphanumeric()) {
///         Some(character) => Err(NameReason(character)),
///         None => Ok(()),
///     };
/// }
///
/// #[typekin::text(valid = check -> NameReason, error = UsernameError)]
/// struct Username(String);
///
/// fn main() {
///     let rejected = Username::try_from_str("ada§").unwrap_err();
///     assert_eq!(
///         rejected.to_string(),
///         "Username: value rejected by check: contains §, which is not allowed",
///     );
/// }
/// ```
///
/// `enforcement = lax` validates panicking ingress (text `+`, friend `of`,
/// `with = default_or_panic`) only with debug assertions, so in release a
/// value can lie outside its domain; a `lax` text publishes no domain.
/// `strict` tests the index of `try_insert`, `try_insert_str`,
/// `try_replace_range`, `try_truncate`, and `try_remove` first and panics
/// with `{Type}: index outside the text or inside a character` instead of
/// `String`'s message. Text has no `unsafe_code` key.
///
/// `friend = typekin _(Source) -> Make`, where `Source` is a typekin text
/// type, converts through `Source::into_inner` and skips validation when
/// every literal of the source's `domain` is in the target's; otherwise it
/// validates. For a target with declarative constraints it skips them when
/// the source's `len` range and allowed characters lie within the
/// target's, or when every literal of the source's `domain` passes them;
/// `parsed` and `valid` callbacks are always checked. A `lax` source,
/// `Self`, an explicit conversion, and a friend without `Make` are errors.
///
/// `without = fn_NAME` removes one generated function that forwards to
/// the owner (`fn_len`, `fn_try_push`); naming a function the type does not
/// generate is an error. The generated traits do not use these functions.
///
/// `#[derive(Default)]` written below `#[typekin::text(..)]` is consumed:
/// typekin removes it from the derive list and generates `Default` and,
/// for a `String` or `&'static str`, `pub const EMPTY: Self` itself, both
/// the empty text without a runtime check. It is accepted without validation, with a `domain` that holds
/// `""`, or with declarative constraints whose `len` admits it; a domain
/// without `""`, such a `len`, `parsed`, and a `valid` callback are errors.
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
/// With `valid` callbacks, opt in with `with = default_or_panic` (instead of
/// the derive): `Default` runs the callbacks on `""` and **panics** when they
/// reject it. There is no `EMPTY`. Without callbacks the flag is an error:
/// typekin decides `""` at expansion there. Both `Default` impls are
/// `const` under `konst = nightly` or `with = konst_default` (nightly:
/// `#![feature(const_trait_impl, const_default)]`).
///
/// ```
/// fn is_short(value: &str) -> bool {
///     return value.len() < 4;
/// }
///
/// #[typekin::text(valid = is_short, with = default_or_panic)]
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
        syn::parse2::<text::maker::Cfg>,
        text::maker::ekran,
    );
}

/// Generates a fixed-width byte identifier: a `[u8; N]` newtype written as
/// `2N` hex digits, such as a serial number, a device UID, or a MAC-like
/// value.
///
/// # Inputs
///
/// - **Required item:** a non-generic tuple struct with exactly one
///   `[u8; N]` field, `N` an integer literal of at least 1.
/// - **Item attributes:** as in [`integral`]; the item may write
///   `#[repr(..)]` and derive `Debug`, `Hash`, `PartialOrd`, or `Ord` beside
///   `without = repr`, `debug`, `hash`, or `ord`.
/// - All configuration arguments are optional.
///
/// # Configuration
///
/// - `fmt = hex_lower | hex_upper`: the case `Debug`, `Display`, and Serde
///   write, `hex_lower` by default; reading accepts either case
/// - `valid = PATH | [PATH, ...]`, each a `fn(&[u8; N]) -> bool`
/// - `error = () | Name`
/// - `noun = "words"` and `message = "words"`: the failure messages' words,
///   as in [`integral`]
/// - `konst = none | stable | nightly`
/// - `with = FLAG | [FLAG, ...]` and `without = FLAG | [FLAG, ...]`: `debug`,
///   `hash`, `ord`, and `repr` (on by default), `display`, `from_str`, and
///   `serde` (off by default)
/// - `hide_in = MODULE | none`, as in [`integral`]
///
/// The type is `Copy`, `Clone`, `Eq`, and, by default, `Ord` (byte by byte)
/// and `Hash`; its `PartialEq` is derived, so constants match as patterns.
/// `Debug` writes `DeviceUid(00a1…)`. Without `valid`, `from_bytes(bytes)`
/// builds it and `From<[u8; N]>` converts; with `valid`,
/// `try_from_bytes(bytes)` and `TryFrom<[u8; N]>` validate and return the
/// rejected bytes, or `Name::Invalid(bytes)` with `error = Name`, an enum
/// as large as the bytes. `bytes()`
/// borrows the array, `raw()` and `From<Type> for [u8; N]` return it,
/// and `AsRef<[u8]>` views it. Under the default `konst = stable` the
/// inherent functions are `const`, so `valid` callbacks must be `const fn`
/// (`konst = none` drops that); `konst = nightly` also derives `Clone` and
/// the comparisons with `derive_const` (nightly:
/// `#![feature(const_trait_impl, derive_const, const_cmp, const_clone)]`).
///
/// `with = display` writes the `2N` digits, zero-padded, without
/// allocating, and honors the formatter's width and alignment.
/// `with = from_str` reads exactly `2N` hex digits of either case without
/// allocating, then runs the callbacks. Its error is `()`; with
/// `error = Name` and `valid` it is the generated `{Type}ParseError`
/// (`Length(usize)`, `Digit(char)`, `Invalid([u8; N])`), and with
/// `error = Name` without `valid` it is `Name` itself (`Length`, `Digit`),
/// each variant with its context. The first character that is not a hex
/// digit is reported before the length, so a length is always a count of
/// hex digits. `error = Name` needs a `valid` callback or `with = from_str`.
///
/// Messages follow [`integral`]: `DeviceUid: text not 24 hex digits` with
/// the length found appended, `DeviceUid: character not a hex digit` with
/// the character, and `DeviceUid: value rejected by not_zero` with the
/// value: the error's `Display` and the Serde rejection append them.
///
/// `with = serde` writes the hex text for human-readable formats and the
/// array's own form, a tuple of `N` bytes, otherwise; it reads the same
/// (and a byte string of length `N`), validating on every path.
///
/// `#[derive(Default)]` written below the attribute is consumed: typekin
/// generates `Default` as zero bytes (for any `N`), which is an error beside
/// `valid`.
///
/// ```
/// const fn not_zero(bytes: &[u8; 12]) -> bool {
///     let mut index = 0;
///     while index < bytes.len() {
///         if bytes[index] != 0 {
///             return true;
///         }
///         index += 1;
///     }
///     return false;
/// }
///
/// #[typekin::bytes(
///     valid = not_zero,
///     error = DeviceUidError,
///     with = [display, from_str],
/// )]
/// struct DeviceUid([u8; 12]);
///
/// fn main() {
///     let raw = [0x00, 0xa1, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0xff];
///     let uid = DeviceUid::try_from_bytes(raw).unwrap();
///     assert_eq!(uid.to_string(), "00a102030405060708090aff");
///     assert_eq!("00A102030405060708090AFF".parse(), Ok(uid));
///
///     let short = "00a1".parse::<DeviceUid>().unwrap_err();
///     assert_eq!(short.to_string(), "DeviceUid: text not 24 hex digits: 4");
///     let zero = DeviceUid::try_from_bytes([0; 12]).unwrap_err();
///     assert_eq!(zero.message(), "DeviceUid: value rejected by not_zero");
/// }
/// ```
#[proc_macro_attribute]
pub fn bytes(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand_hideable(
        attr,
        item,
        syn::parse2::<bytes::Cfg>,
        bytes::ekran,
    );
}

/// Generates a `Duration` newtype held as a whole number of one unit.
///
/// # Inputs
///
/// - **Required item:** a non-generic tuple struct with exactly one private
///   `Duration` field (`Duration`, `core::time::Duration`, or
///   `std::time::Duration`).
/// - **Item attributes:** as in [`integral`]; the item may write
///   `#[repr(..)]` beside `without = repr` and derives nothing itself.
/// - **Required argument:** `unit = nanos | micros | millis | secs | mins |
///   hours`.
/// - All other configuration arguments are optional.
///
/// # Configuration
///
/// - `domain = SET`: the counts of `unit` the type admits, in the integral
///   `domain` language over `u64` (`1..=300000`, `(1..=9 | 60..) & !{30}`)
/// - `konst = none | stable | nightly`
/// - `error = () | Name`
/// - `noun = "words"` and `message = "words"`, as in [`integral`]
/// - `friend = SPEC | [SPEC, ...]`, each `-> Make`, `-> Rel`, or both
/// - `lit_name = name` and `lit_path = crate::path::Type`
/// - `with = FLAG | [FLAG, ...]` and `without = FLAG | [FLAG, ...]`:
///   `serde`, `from_str`, `display`, `math_add`, `math_sub`, `math_mul`,
///   `math_div`, `lit_macro`, `rt`, and `repr`, `domain_consts`, and
///   `fn_from_count_clamped` (on by default)
/// - `hide_in = MODULE | none`
///
/// The type holds its `Duration`, so `raw()` and `From<Self> for Duration`
/// are free; `count()` is the number of units it holds. `try_from_count(u64)`
/// and `try_make(Duration)` validate: `try_make` rejects a duration that is
/// no whole number of units (never rounding) and, below a second, one whose
/// count exceeds `u64::MAX`. Without `error = Name` they return the rejected
/// count or `Duration`. The type is `Copy`, `Clone`, `Debug`
/// (`Timeout(500ms)`), `Eq`, `Ord`, and `Hash`, and `repr(transparent)`
/// unless `without = repr`.
///
/// A `Duration` holds at most `u64::MAX / 60` minutes and `u64::MAX / 3600`
/// hours: for `mins` and `hours` a `domain` admitting more is an error, and
/// without a `domain` the count is validated against that bound
/// (`..=307445734561825860` minutes).
///
/// With a `domain`, `MIN` and `MAX` are the durations of its least and
/// greatest count and `DOMAIN` is the domain as written (flag
/// `domain_consts`; a domain typekin cannot bound, such as
/// `count_ones in {3}`, needs `without = domain_consts`).
/// `from_count_clamped(u64)` clamps a count into a domain that is one
/// interval (flag `fn_from_count_clamped`; dropped for a domain with holes);
/// without a `domain` it clamps `mins` and `hours` to what a `Duration`
/// holds and keeps every count of the other units.
///
/// ```
/// use core::time::Duration;
///
/// #[typekin::duration(
///     unit = millis,
///     domain = 1..=300000,
///     with = [serde, from_str, display],
/// )]
/// pub struct Timeout(Duration);
///
/// fn main() {
///     let timeout = Timeout::try_from_count(500).unwrap();
///     let duration: Duration = timeout.into();
///     assert_eq!(duration, Duration::from_millis(500));
///     assert_eq!(timeout.count(), 500);
///     assert_eq!(timeout!(500), timeout);
///     assert_eq!("500".parse::<Timeout>(), Ok(timeout));
///
///     let fraction = Duration::from_micros(1500);
///     assert_eq!(Timeout::try_make(fraction), Err(fraction));
///
///     assert_eq!(Timeout::MIN.count(), 1);
///     assert_eq!(Timeout::DOMAIN, "1..=300000");
///     assert_eq!(Timeout::from_count_clamped(400_000), Timeout::MAX);
/// }
/// ```
///
/// Failure messages follow [`integral`], with the unit as the subject:
/// `Timeout: millis not in 1..=300000: 500000`,
/// `Timeout: duration not a whole number of millis: 1.5ms` (the context is
/// the `Duration`'s `Debug`), and below a second
/// `Timeout: duration longer than u64::MAX millis`. `error = Name` generates
/// `Name`, an enum of `NotWhole(Duration)`, `TooLong(Duration)`, and
/// `Invalid(u64)` as far as the configuration can reject each, for
/// `try_make`; `{Type}CountError`, with `Invalid(u64)` where the count is
/// validated (else uninhabited), for `try_from_count`; and
/// `{Type}ParseError` for `FromStr`. Each `Result` keeps the size it has
/// without `error`.
///
/// `with = serde` writes and reads the count as a `u64`, revalidating what
/// it reads. It also generates a Serde `with` module beside the type,
/// `{type}_serde` (`timeout_serde`), for a plain `Duration` field, and
/// `{type}_serde::option` for an `Option<Duration>` one: the same format,
/// and serializing fails where the type would reject the duration. A module
/// cannot be declared inside a type, so it is not `Timeout::serde`.
/// `from_str` reads a count as `u64::from_str` does (no unit suffix), and
/// `display` writes the count.
///
/// `math_add` and `math_sub` (`Self` operands), `math_mul` and `math_div`
/// (`u64` factors) each generate the operator, its assignment, and
/// `checked_add` …: the count is computed with checked arithmetic, then
/// validated. The operators **panic** on overflow, division by zero, or a
/// count the domain rejects; the `checked_*` forms return `None`.
///
/// `friend = _(Type) -> Make` converts `Type` into a `Duration` (`Into`, or
/// a `conversion(Type)` function) and builds through `of`, which
/// **panics** on a rejected duration, or `try_of`, which returns
/// `try_make`'s error. `-> Rel` compares with the friend
/// (`PartialEq` and `PartialOrd`); `_(Duration) -> Rel` also compares a
/// `Duration` on the left.
///
/// `konst = stable` (the default) makes `count`, `raw`, `try_from_count`,
/// `try_make`, and the `checked_*` forms `const`, and generates the literal
/// macro (`timeout!(500)`, a compile-time checked count) where the count is
/// validated. `nightly` also makes the operators, `From<Self> for Duration`,
/// and the friend protocol `const` impls. Comparisons stay non-const:
/// `Duration`'s own are not `const`.
///
/// The Serde module refers to the type through `super::`, so it does not
/// work for a type declared inside a function body.
#[proc_macro_attribute]
pub fn duration(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return expand_hideable(
        attr,
        item,
        syn::parse2::<duration::Cfg>,
        duration::ekran,
    );
}

/// Generates a capability protocol for a concrete relationship type.
///
/// # Inputs
///
/// - **Required item:** a non-generic struct, enum, or union.
/// - **Required argument:** `relation = Type`.
/// - **Required capability:** at least one capability supplied by `friend` or
///   `extra_caps`.
/// - All other configuration arguments are optional.
///
/// # Configuration
///
/// - `value = Type`, `seal = Ident`, and `conversion = Ident`
/// - `friend = SPEC | [SPEC, ...]`
/// - `extra_caps = Ident | [Ident, ...]`
/// - `scope = self | _ | [visibility] module_name`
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

fn profiled_integral(
    profile: ProfileKind,
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let item = proc_macro2::TokenStream::from(item);
    let kind = match profile_kind(profile, &item) {
        Ok(kind) => kind,
        Err(error) => return error.into_compile_error().into(),
    };

    let parser = move |attr: proc_macro2::TokenStream| {
        let parser = |input: syn::parse::ParseStream| {
            return integral::cfg::Cfg::parse_kind_with_profile(
                input,
                profile,
                kind,
            );
        };
        return parser.parse2(attr);
    };

    return expand_hideable(attr, item.into(), parser, |attr, item| {
        integral::maker::ekran(Box::new(attr), item)
    });
}

/// The value kind a fixed-profile entry point expands `item` as.
///
/// The kind decides friend expansion and flag defaults, so it is read from
/// the value field before the configuration is parsed. Only `point` accepts
/// an `f32`/`f64` field.
fn profile_kind(
    profile: ProfileKind,
    item: &proc_macro2::TokenStream,
) -> syn::Result<integral::cfg::Kind> {
    return match (float_field(item), profile) {
        (None, _) => Ok(integral::cfg::Kind::Int),
        (Some(_), ProfileKind::Point) => Ok(integral::cfg::Kind::Float),
        (Some(span), profile) => Err(syn::Error::new(
            span,
            format!(
                "the {} profile requires an integer value field",
                profile.name()
            ),
        )),
    };
}

/// The span of the item's first field type when it is `f32` or `f64`.
fn float_field(item: &proc_macro2::TokenStream) -> Option<proc_macro2::Span> {
    let item = syn::parse2::<ItemStruct>(item.clone()).ok()?;
    let field = item.fields.iter().next()?;
    return match &field.ty {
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

/// Parses `attr` and `item`, then expands them with panics caught.
fn expand<C, I>(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
    ekran: fn(C, I) -> syn::Result<proc_macro2::TokenStream>,
) -> proc_macro::TokenStream
where
    C: Parse + UnwindSafe,
    I: Parse + UnwindSafe,
{
    let attr = match syn::parse::<C>(attr) {
        Ok(it) => it,
        Err(error) => return error.into_compile_error().into(),
    };
    let item = match syn::parse::<I>(item) {
        Ok(it) => it,
        Err(error) => return error.into_compile_error().into(),
    };
    return zz_runner::catching(move || ekran(attr, item)).into();
}

/// Parses `attr` and `item`; when `hide_in` is on, parses them again with
/// `self::`/`super::` paths re-anchored for the private module. Then expands
/// them with panics caught.
fn expand_hideable<C, I>(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
    parse_attr: impl Fn(proc_macro2::TokenStream) -> syn::Result<C>,
    ekran: impl FnOnce(C, I) -> syn::Result<proc_macro2::TokenStream> + UnwindSafe,
) -> proc_macro::TokenStream
where
    C: zz_hide::HideCfg + UnwindSafe,
    I: zz_hide::Hideable + UnwindSafe,
{
    let attr = proc_macro2::TokenStream::from(attr);
    let item = proc_macro2::TokenStream::from(item);
    let parsed = parse_attr(attr.clone()).and_then(|cfg| {
        return Ok((cfg, syn::parse2::<I>(item.clone())?));
    });
    let (cfg, parsed_item) = match parsed {
        Ok(it) => it,
        Err(error) => return error.into_compile_error().into(),
    };
    let (cfg, item) = match cfg.hide_in().module_for(parsed_item.ident()) {
        None => (cfg, parsed_item),
        Some(_) => match zz_hide::reparse(attr, item, parse_attr) {
            Ok(it) => it,
            Err(error) => return error.into_compile_error().into(),
        },
    };
    return zz_runner::catching(move || ekran(cfg, item)).into();
}
