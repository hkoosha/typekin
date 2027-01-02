---
type: domain
title: "Friends and comparisons"
description: "Declaration syntax, capabilities, consuming conversion and comparison impls."
sources:
  - resource: "typekin friendship and friend protocols, family dispatch, ADRs 0019, 0020 and 0024"
---
# Friends and comparisons

## Friend syntax

- `friend` and `mapped` each accept one entry or a bracketed list. An entry is `[CAPABILITY + ... for] Type` under
  `friend` and `[CAPABILITY + ... for] function(Type) [-> INTEGER]` under `mapped`. Integers and floats default an
  omitted capability to `Math`; text and bitflag's root require it. A type declared twice, under either key, is an error
  at the second declaration in every family but standalone `friend`.
- A `friend` is a primitive or a type that publishes its domain (`Kin`), vouched or not. It is read through `raw()`
  (`into_inner()` for text), never through `Into`. An entry without a `Kin` impl fails at the trait bound, and a
  conversion under `friend` at parse time with the `mapped` entry to write.
- Only a vouched `friend` skips checks. Any other is downgraded at compile time (`const { !DOMAIN.is_vouched() }`) and
  checked like a `mapped` value: `Make` validates and reports as usual; the seal conversion (`published_conversion`)
  validates for `Within` and tests the raw type's range for `Rel`, `Math` and `Bit`; `Rescale` tests the source's hull.
  Those panic, under `checked` too: the type published its values wrongly. The compile-time proofs run either way, so
  the same declarations compile with and without vouching. Never reject a `friend` for not vouching.
- A `mapped` type is converted by the author's function and always validated in full. It takes no `Within` or `Rescale`.
- A `mapped` function returns the raw type unless `-> INTEGER` (`Friend::returns`) names another primitive integer. rustc
  checks both at the function: the call is typed (`identity::<INTEGER>`) before the cast, which would accept any integer.
  Only integer-backed types take it (`CapabilityPolicy::returns`); float, text, bitflag's root and standalone `friend`
  reject it. One that may not fit at some pointer width is for `Make` alone: `reject_lossy_returns` runs after the
  implicit grants, because the type's own primitive holds `Rel` and `Math` by default.
- Do not restore the obsolete `_(Type)`, `self(Type)`, `typekin`, `via`, `-> Capability` or `conv`/`cap` grammars.
- Standalone `#[typekin::friend]` takes only `mapped`: a relation has no domain. The author selects the relation,
  capability names and protocol scope. Each capability exposes the same consuming conversion. Repeated declarations of
  one source merge only for disjoint capabilities and the same function. Every source and the relation itself get
  `Make`; `of` passes the converted value to `Self::of_parts` with no generated validation or `try_of`.

## Construction and capabilities

- Friend conversions consume the friend and return the relation by value. Do not restore blanket forwarding through `&T`
  or `&mut T`. Friendship is an infallible contract; use Rust's `TryFrom`/`TryInto` for expected rejection.
- Type `try_of` accepts every `Make` friend and reports the same rejection as the target's `try_make` (ADR 0024).
  A friend whose value may not fit the raw type (`Maker::narrow_source`), a `mapped` one with such a return type
  included, reports `Option<Raw>` instead: `Some` for a
  value that fits but is invalid, `None` for one that does not fit, and with the overlay `error` `Invalid` and
  `Unrepresentable`. The declaration alone decides that, so a published typekin friend counts even where all its values
  fit, unless it is `Within` or converts exactly (`Rel`, `Math`, `Bit`). Each friend's impl names its error
  (`Rejection`).
  Ordinary `of` accepts the same friends and panics on rejection. Under `checked`, `try_of` stays available but `of`
  exists only for `Within` friends, even where a `Make` friend's domain proves validation. A packed record's raw core has neither
  (`Cfg::without_of`). The shared protocol emitter selects `Construction::reporting` (`or_err` instead of `make`, or
  a reporting constructor beside it) and `TryMakeWith` per friend: the target's, or `Ok` of a `Within` friend's
  `make`. `Implied` puts the constant `IMPLIED_{n}` before either method: where the friend's domain proves the whole
  validation, it constructs through `within`; otherwise everything is checked.
- A downstream implementation generic over every token can reach constructors and checked methods
  through default dispatch. Keep those defaults validating. Operator syntax requires local eligibility; only an
  implementation for operands covered by a proof can use that proof to skip validation.
- Root integral friends recognize `Make`, `Math`, `Bit`, `Rel`, `Within`, and `Rescale`.
  `Math` implies `Make` and `Bit`, `Bit` implies `Make`, and `Rel` enables comparisons with `Copy` friends. `Within`
  implies `Make` and changes how `Make` constructs; under `checked` only its friends keep `of`.
  `Rescale` has its own trait, whose `make` rescales instead of using the seal conversion.
- The type's own primitive is a friend without being declared (ADR 0024): `Cfg::primitive`, `Math`, `Bit` (integers),
  and `Rel` by default, each overlay's `OverlaySpec::primitive` replacing it (`Rel` under `limit`, nothing under the
  other restricted overlays), plus `Make` for an unvalidated type (and every primitive that casts into it safely);
  the type is its own `Make` friend for `of`. A declared friend only adds capabilities; `without` removes none. The
  friend protocol emits each capability trait where something uses it (a friend holding it, an operator slot dispatching
  on it, `of`), the seal where a trait or the type's own friendship needs it.
- Same-type integral arithmetic and bitwise operations are controlled by `self_math` and `self_bit`, not by declaring
  the type as a friend.

## Relations, derives and Copy

- Each `Rel` friend `R` gets its own `PartialEq<R>` and `PartialOrd<R>`, never one impl over a parameter, so a caller's
  own comparison with another type compiles beside them (ADR 0020). A friend type naming the type's generic
  parameters bounds them on `R: Seal + Copy`; a concrete friend's on `R: Copy` alone, which a friend without `Copy`
  makes false, so rustc reports only that and skips borrow-checking the body. A declared friend's `Copy` is also
  asserted where it is declared (`machinery::friend::assert_copy`), so a `Rel` friend without `Copy` fails there, even
  where nothing compares with it.
- `W == P` is the type's own primitive's `Rel` friend impl. The primitive compares on the left only with
  `overlay = primitive_left` (off by default; ADR 0024): typekin then emits `PartialEq<W> for P` and `PartialOrd<W> for P`
  beside the friend impls, under the same comparison parts and constness (the orphan rule allows them because `W` is
  local); without the primitive's `Rel` it is an error. By default they are absent because an impl on a primitive
  breaks inference (`byte == "5".parse().unwrap()`, E0283) in every crate that links the type's. Only the raw
  primitive gets them; another `Rel` friend may be a typekin type whose own friend impls could overlap.
- `total_float` compares with itself and its `Rel` friends using [total semantics](numeric-domains.md#float-membership-and-totality),
  never a derive. No implicit or explicit `Rel` with a primitive float, and no `primitive_left`: mixed equality would
  violate transitivity through `-0.0 == +0.0`. Conversions of other `Rel` friends must preserve equality and ordering.
- Same-type comparisons are core's derives wherever typekin can derive them (`Cfg::derived_comparison`, ADR 0019),
  `derive_const` where each is const: `PartialEq`, and on integers `Eq`, where `==` is structural
  (`Cfg::structural_eq`), so constants match as patterns; `PartialOrd`, and on integers `Ord`, where ordering is too
  (`Cfg::structural_ord`: not niche storage, which encodes the value; enum storage's enum derives the same comparisons).
  The type is then not its own `Rel` friend, not even when declared (`Rel for Self`), since those impls would
  overlap the derive. Generic types (a derive would bound the parameters), a bitflag value type the user declares,
  and pattern storage (a pattern type has no `PartialEq`) keep comparing with themselves as a `Rel` friend; what is not
  derived is written by hand. A float has no derivable `Eq` or `Ord`, and derives `PartialOrd` only off AArch64 and ARM:
  there core's default `ge` costs instructions, so every float `PartialOrd` impl writes `lt`, `le`, `gt`, and `ge` out
  (`impls::explicit_float_order`, guarded by `test_partial_ord_asm_slow.rs`). Text derives all four.
  In the `>=` comparison at levels `1` and `s`, the default took eight instructions instead of three on AArch64
  and eleven instead of five on ARMv7. Keep direct comparisons on those targets, including at `z`.
- Integer- and float-backed types are always `Copy` and `Clone`, typekin's (ADR 0019): generated code reads
  `Self::raw(*self)`, a `Rel` friend's `Copy` is asserted, and packed values structs derive `Copy` over their fields.
  There is no part `copy` or `clone` on them, and an item's own `#[derive(Copy)]`/`#[derive(Clone)]` is
  the unsupported-attribute error. Typekin doesn't check that `PartialOrd`, `Eq` and `Ord` have the `PartialEq` they
  need: rustc reports it (ADR 0022).

## Text, flag and primitive conversions

- Text recognizes `Make` only; it compares with itself (derived) and, by `PartialEq<str>` and `PartialEq<&str>`, with a
  string slice on its right (never mirrored: an impl on `str` reaches every `str` comparison in the consumer's crate),
  so a `Rel` friend is an error, and so is a friend without capabilities. It uses the facet module's `Make` (for `of`,
  panicking) and `TryMake` (for `try_of`, `try_make`'s error).
- Bitflag's root grants only `Bit` for enum-left operations, without the integer implication to `Make`. Its nested
  integral friends control value operations and use integral capabilities, `Within` included.
- Float friends: `Math` implies `Make` only; `Bit` and `Rescale` are rejected. `Within` requires an exact
  source as in ADR 0026, and so does every other typekin friend. Primitive friends convert with `as`, so `Make` may round, while `Rel` and `Math` need a lossless source. Integer primitive friends likewise:
  `Rel`, `Math`, and `Bit` need a source lossless at every pointer width (else an error at the capability), and `Make`
  from a wider one tests the value against the raw type's range before the `as` and fails on it as on an invalid value,
  never storing a truncated value. A typekin friend's values are proven to fit for `Rel`, `Math`, and `Bit`
  (`FRIEND_PROOF_{n}`) and range-tested for `Make`.

For conversions using published domains see [Within, Rescale and implied checks](within.md). For shared traits see [facet dispatch](facets.md).
