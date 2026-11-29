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

use crate::zz_lib::Named as _;
use crate::zz_profile_integral::ProfileKind;
use crate::zz_values::F;

pub(crate) mod bitflag;
pub(crate) mod float;
pub(crate) mod friendship;
pub(crate) mod integral;
pub(crate) mod integral_cfg;
pub(crate) mod integral_compute;
pub(crate) mod integral_error;
pub(crate) mod integral_forward;
pub(crate) mod integral_friend;
pub(crate) mod integral_impls;
pub(crate) mod integral_items;
pub(crate) mod integral_proof;
pub(crate) mod integral_within;
pub(crate) mod marker_tree;
pub(crate) mod packed;
pub(crate) mod text;
pub(crate) mod zz_conv;
pub(crate) mod zz_domain;
pub(crate) mod zz_domain_closure;
pub(crate) mod zz_domain_float;
pub(crate) mod zz_domain_int;
pub(crate) mod zz_domain_within;
pub(crate) mod zz_domain_within_const;
pub(crate) mod zz_flags;
pub(crate) mod zz_forward;
pub(crate) mod zz_friend;
pub(crate) mod zz_hide;
pub(crate) mod zz_lib;
pub(crate) mod zz_lit;
pub(crate) mod zz_names;
pub(crate) mod zz_profile_integral;
pub(crate) mod zz_runner;
pub(crate) mod zz_values;

// Never compiled into the library: `src/e2e/mod.rs` is the root of the `e2e`
// test target (Cargo.toml). The declaration only makes `cargo fmt` reach it.
#[cfg(any())]
mod e2e;
#[cfg(test)]
mod unit;

/// Generates a transparent primitive-integer newtype and its configured API.
///
/// # Inputs
///
/// - **Required item:** a tuple struct with exactly one primitive integer field.
///   Generic integral structs require that value field to be private.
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
/// - `refine = SET` beside `domain`: the accepted domain, a subset of
///   `domain` that validation checks while other types see `domain`
/// - `friend = SPEC | [SPEC, ...]`, where `SPEC` is
///   `conversion(Source) -> CAPABILITY | [CAPABILITY, ...]`, or
///   `[typekin] _(Source) [via Type] -> ...`
/// - `with = FLAG | [FLAG, ...]` and `without = FLAG | [FLAG, ...]`
/// - `get_raw = PATH`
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
/// - `prove = OP | [OP, ...]`: operations that must be proven closed over the
///   domain, each an operator flag (`math_add`, `math_add(Rhs)`) or a
///   `core_int` method (`abs`)
/// - `lit_name = IDENT` and `lit_path = crate::PATH::Type` for the literal
///   macro
/// - `noun = "words"` and `message = "words"`: failure messages in your own
///   words (below)
///
/// `PROFILE` is `int`, `circular`, `delta`, `sequential`, `wrapping`, `point`,
/// `nominal`, `counter`, or `limit`. A profile body accepts `with` and
/// `without`; only `circular` also accepts `precedes = bool`. `FACET` is one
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
/// By default the item and its generated code live in a private module named
/// `__` plus the snake-cased type name (`hide_in = MODULE` picks the name) and
/// are re-exported at the call site, so the tuple constructor and a private
/// field stay unreachable even from the defining module. `hide_in = none`
/// disables this; `get_raw` and a custom `_or_panic` require it.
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
/// (`try_of` returns `Result<Self, Raw>` for every friend), `map` (`try_map`
/// remains), and the `core_int`, `core_float`, and `float_math` functions
/// returning a validated `Self` (`checked_*` and reads remain). `of` stays
/// for `Within` friends (`via` friends included), whose values are proven
/// valid at compile time, and still constructs without a runtime check.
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
/// adds a checked form to the operations that cannot fail too. Beside it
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
/// expansion fails, as it does for `FIRST`.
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
/// `FLAG` is an integral generation, operation, friendship, storage, or
/// `konst_*` flag. `Math` expands to `Make` and `Bit` for integral friends,
/// and `Bit` implies `Make`; that `Make` validates the friend's value.
/// Where the wrapper compares with its primitive (`self_friend_rel`, on by
/// default, or a `Rel` friend declared for the primitive), the primitive also
/// compares with the wrapper: `len > limit` as well as `limit < len`.
///
/// A non-generic wrapper derives its same-type `PartialEq`, so its constants
/// match as patterns (`match status { TIMEOUT => .., _ => .. }`); its other
/// comparisons stay friend impls. Generic wrappers, whose derive would bound
/// their parameters, and `Wrapping` storage under a const `==` compare with
/// themselves through a hand-written impl and do not match constants.
///
/// `_(Source) -> Within` constructs without validation once rustc has
/// proven at compile time that every value of `Source` (an integral wrapper,
/// a bitflag value type, or a primitive integer) lies in the domain; a
/// failed proof is a compile error naming a counterexample. `Within` implies
/// `Make`, converts through the source's raw value, and takes no explicit
/// conversion. Sources publish what the proof reads unless
/// `without = within_source`; generic targets prove where they are
/// instantiated, so `cargo build` reports their failures.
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
/// and below `panic_at = anything` the friend keeps `of`. `typekin` friends
/// take `via` too (`typekin _(Reading) via Small -> Make`). Whatever the
/// conversion returns is trusted as a valid `Type`, as every `Within`
/// source is; `via` beside an explicit conversion, on a primitive friend,
/// without `Within` or `typekin`, in facets, and outside integral targets is
/// an error.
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
/// Proofs: for every integer, typekin decides at expansion, per operation,
/// right-hand side, and pointer width, whether the domain makes a check
/// impossible to fail, and drops it: validation of a closed result, and
/// the overflow or division-by-zero test the domain rules out. A proof
/// needs written evidence for the operation and runs when each domain has
/// at most 8 intervals at every width; `with = proven` raises that to 16,
/// `without = proven` turns proofs off. `prove = [..]` lists operations
/// that must be proven and fails expansion with a counterexample otherwise.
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
/// Storage: the private field is `NonZero` when the domain excludes zero
/// (`with = non_zero` adds that constraint, `without = non_zero` keeps the
/// primitive), and `Wrapping` under the `wrapping` profile. A private
/// validated field whose domain hull holds at most 256 values at every
/// pointer width, narrower than the raw type, is stored as a generated
/// `__{Type}Storage` enum by default, so rustc knows the range; `size_of`
/// is unchanged. `without = enum_storage` turns it off; under
/// `unsafe_code = deny` or `lax` it is off unless `with = enum_storage`
/// asks for it (up to 4096 values). An explicit `with = as_ref_` keeps the
/// primitive, or `NonZero` beside a domain without zero.
/// `with = narrow_storage` instead stores the narrowest primitive of the
/// same signedness that holds the hull, which changes `size_of`. `raw()`
/// always returns the declared primitive. `AsRef<raw>` exists on primitive
/// storage, and on `NonZero` storage only under `unsafe_code = allow`.
///
/// Two opt-in storages give `Option<W>` the size of `W` where the domain
/// leaves a value out, each an alternative to enum and narrow storage that
/// turns default enum storage off, needs a private field and generated
/// field access, and has no `AsRef<raw>`:
///
/// - `with = niche_storage`: a domain that admits 0 and excludes some value
///   at every pointer width (one without 0 is `NonZero` already) is stored
///   in `NonZero` with an excluded value moved onto 0: `!raw` when unsigned
///   `MAX` or signed `-1` is excluded, `raw ^ MIN` when signed `MIN` is,
///   else `raw.wrapping_sub(e)` for the excluded `e` past the hull or next
///   to a hole, per pointer width where that differs. Reads decode and
///   writes encode, one instruction each (comparisons are free under `!`
///   and `^ MIN`); `Option<Option<W>>` stays wider. Under `unsafe_code =
///   deny` writes test `NonZero::new`. Bitflag value types take it through
///   their nested `integral = [with = niche_storage]`; `Wrapping` storage
///   rejects it.
/// - `with = pattern_storage`: the field is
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
/// #[typekin::integral(domain = ..=4_000_000_000, with = niche_storage)]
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
        syn::parse2::<integral_cfg::Cfg>,
        |attr, item: ItemStruct| integral::ekran(Box::new(attr), item),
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
///   operators, binary/octal/hex formatting).
/// - `domain` uses float constants (`0.0..=1.0 & !{0.5} & is_finite`).
///   Ranges, rosters, and multiples reject NaN; their complements (`!{0.5}`)
///   admit it. A domain that rejects NaN makes the type NaN-free: it then gets
///   `Eq`, `Ord`, and `Hash` when its value field is private. Other
///   types have none of them, and asking for them is an error.
/// - `math = core | std | nightly` selects where `floor`, `sqrt`, … come from
///   in domains and the `float_math` API: `std` uses inherent methods,
///   `nightly` uses `core::fNN::math` (no_std, `#![feature(core_float_math)]`).
/// - `Math` friends grant `Make` and arithmetic only; `Bit`, `Within`, and
///   `typekin` friends are rejected, and so is `unsafe_code`: float code has
///   no `unsafe` form.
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
        return integral_cfg::Cfg::parse_float.parse2(attr);
    };

    return expand_hideable(attr, item, parser, |attr, item: ItemStruct| {
        integral::ekran(Box::new(attr), item)
    });
}

/// Generates an integral newtype with the fixed `int` profile.
///
/// Equivalent to `#[typekin::integral(profile = int, ...)]`: it takes the item
/// and every configuration argument of [`integral`] except `profile`.
#[proc_macro_attribute]
pub fn int(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    return profiled_integral(ProfileKind::Int, attr, item);
}

/// Generates an integral newtype with the fixed `circular` profile.
///
/// Equivalent to `#[typekin::integral(profile = circular, ...)]`: it takes the
/// item and every configuration argument of [`integral`] except `profile`,
/// plus `precedes = bool`, which configures the selected circular profile
/// directly.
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
/// `next()`, and `saturating_next()`. It drops every operator, comparison
/// with the primitive, and the `core_int` methods, like `sequential` without
/// `+`, `-`, and `Neg`. `next()` is `self + 1` with checked arithmetic: past
/// the maximum or the domain it panics, and below `panic_at = anything` it
/// returns `Result<Self, Option<Raw>>` as the operators do.
/// `saturating_next()` returns `self` where `next()` would fail.
///
/// The three are the flags `first`, `fn_next`, and `fn_saturating_next`,
/// which other linear profiles take too. `FIRST` is found at expansion, so
/// `valid` callbacks need `without = first`.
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
/// - **Required representation:** exactly one numeric representation from
///   `repr = TYPE` or `#[repr(TYPE)]` on the enum.
/// - All other configuration arguments are optional.
///
/// # Configuration
///
/// - `konst = none | stable | nightly`
/// - `repr = TYPE`, `suffix = "Ident"`, and `value_name = "Ident"`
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
/// `error = Name` names the value type's error enum, and the value type's
/// `FromStr` fails with `{Value}ParseError`; the enum's `FromStr` keeps
/// `()`.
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
/// - **Required argument:** `repr = u8 | u16 | u32 | u64 | u128`.
/// - All other configuration arguments are optional.
///
/// # Configuration
///
/// - `konst = none | stable | nightly`
/// - `hide_in = MODULE | none`
/// - `values_name = Ident` (default `{Type}Values`)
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
///
/// `enforcement` and `unsafe_code` are accepted and change nothing: a record
/// has no operations to check, and its generated code has no `unsafe` form.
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

/// Generates a validated `String` newtype.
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
/// - **Required item:** a non-generic tuple struct with exactly one unqualified
///   `String` field.
/// - All configuration arguments are optional.
///
/// # Configuration
///
/// - `std = bool` and `konst = none | stable | nightly`
/// - `valid = CALLBACK | [CALLBACK, ...]` or `domain = {"literal", ...}`,
///   where `CALLBACK` is `PATH` or `PATH -> Reason`
/// - `error = () | Name`
/// - `noun = "words"` and `message = "words"`: the failure messages' words,
///   as in [`integral`]
/// - `friend = SPEC | [SPEC, ...]`
/// - `enforcement = lax | invariant | strict`
/// - `with = FLAG | [FLAG, ...]` and `without = FLAG | [FLAG, ...]`
/// - `tree = NODE | [NODE | without = FLAGS, ...]`
/// - `hide_in = MODULE | none`
///
/// `valid` and `domain` are mutually exclusive. Text friends accept `Make`
/// only; `Make` needs a conversion callback or the `typekin` marker. Text
/// always compares with itself, so a `Rel` friend is an error. Set
/// `std = false` for an `alloc`-backed generated API. `error = Name`
/// generates the zero-sized `Name`, with a message naming the type and its
/// validation, in place of `()` in every fallible result; the rejected
/// candidate is still dropped. A failure message writes a `domain`'s members
/// in `str`'s `Debug` form (`Proto: value not in {"tcp", "udp"}`), and the
/// Serde rejection appends the rejected string.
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
/// validates. A target with `valid` callbacks always validates. A `lax`
/// source, `Self`, an explicit conversion, and a friend without `Make` are
/// errors.
///
/// `without = fn_NAME` removes one generated function that forwards to
/// `String` (`fn_len`, `fn_try_push`); naming a function the type does not
/// generate is an error. The generated traits do not use these functions.
///
/// `#[derive(Default)]` written below `#[typekin::text(..)]` is consumed:
/// typekin removes it from the derive list and generates `Default` and
/// `pub const EMPTY: Self` itself, both the empty `String` without a runtime
/// check. It is accepted without validation or with a `domain` that holds
/// `""`; a domain without `""` and a `valid` callback are errors. Written
/// above the attribute, the derive runs before typekin sees the item and
/// cannot reach the hidden field.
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
    return expand_hideable(attr, item, syn::parse2::<text::Cfg>, text::ekran);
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
/// - `mod = _ | [visibility] module_name`
///
/// `SPEC` is `conversion(Source) -> Capability | [Capability, ...]`. `scope`
/// and `mod` are mutually exclusive; omitting both emits the protocol in an
/// anonymous `const` scope.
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
            return integral_cfg::Cfg::parse_kind_with_profile(
                input,
                profile,
                kind,
            );
        };
        return parser.parse2(attr);
    };

    return expand_hideable(attr, item.into(), parser, |attr, item| {
        integral::ekran(Box::new(attr), item)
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
) -> syn::Result<integral_cfg::Kind> {
    return match (float_field(item), profile) {
        (None, _) => Ok(integral_cfg::Kind::Int),
        (Some(span), profile) if !profile.spec().float => Err(syn::Error::new(
            span,
            format!(
                "the {} profile requires an integer value field",
                profile.name()
            ),
        )),
        (Some(_), ProfileKind::Point) => Ok(integral_cfg::Kind::Float),
        (Some(span), _) => Err(syn::Error::new(
            span,
            "use #[typekin::float] for f32/f64 value fields",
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
