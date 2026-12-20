---
type: domain
title: "Friends and comparisons"
description: "Declaration syntax, capabilities, consuming conversion and comparison impls."
sources:
  - resource: "typekin friendship and zz_friend protocols, family dispatch, ADRs 0019, 0020 and 0024"
---
# Friends and comparisons

## Friend syntax

- `friend` accepts one declaration or a bracketed list. A declaration uses `conversion(SourceType)` or typed
  `_(SourceType)` (optionally followed by `via Type` for numeric targets with `Within`, `Rescale`, or `typekin`),
  optionally followed by `-> Capability` or a bracketed capability list. Integral defaults an omitted capability to
  `Math` and also accepts `self(PrimitiveType)`; bitflag's root defaults to no capabilities. A bare `_` is not a friend
  declaration. A friend that grants no capability, and a friend declared twice (at the second declaration), are errors
  in every family but standalone `friends`.
- Typed `_` uses implicit conversion in integral and bitflag protocols. Text requires a callback for `Make` (`typekin`
  friends convert through `into_inner` instead); standalone `friends` requires an explicit conversion when expanded. Do
  not restore the obsolete `conv`/`cap` argument grammar.
- In standalone `friends`, the author selects the relation, capability names and protocol scope. Each capability
  exposes the same consuming conversion. Repeated declarations of one source merge only for disjoint capabilities
  and the same conversion. Every source and the relation itself get `Make`; `of` passes the converted value to
  `Self::of_parts` with no generated validation or `try_of`.

## Construction and capabilities

- Friend conversions consume the friend and return the relation by value. Do not restore blanket forwarding through `&T`
  or `&mut T`. Friendship is an infallible contract; use Rust's `TryFrom`/`TryInto` for expected rejection.
- Wrapper `try_of` accepts every `Make` friend and reports the same rejection as the target's `try_make` (ADR 0024).
  Ordinary `of` accepts the same friends and panics on rejection. Under `checked`, `try_of` stays available but `of`
  exists only for `Within` friends, not ordinary `Make` or `typekin` friends. A packed record's raw core has neither
  (`Cfg::without_of`). The shared protocol emitter selects `Construction::reporting` (`_or_err` instead of `make`, or
  a reporting constructor beside it) and `TryMakeWith` per friend: the target's, a `typekin` friend's own so implied
  checks stay skipped, or `Ok` of a `Within` friend's `make`.
- In facet modes a downstream implementation generic over every token can reach constructors and checked methods
  through default dispatch. Keep those defaults validating. Operator syntax requires local eligibility; only an
  implementation for operands covered by a proof can use that proof to skip validation.
- Root integral friends recognize `Make`, `Math`, `Bit`, `Rel`, `Within`, and `Rescale`, and the `typekin` marker.
  `Math` implies `Make` and `Bit`, `Bit` implies `Make`, and `Rel` enables comparisons with `Copy` friends. `Within`
  implies `Make` and changes how `Make` constructs; it has a protocol trait only under `checked`, where it keeps `of`.
  It converts through the source's raw value (a `via` friend through its `via` type's, after `Into`), so an explicit
  conversion beside it is an error; so does `Rescale`, whose own trait's `make` rescales instead of using the seal
  conversion.
- The wrapper's own primitive is a friend without being declared (ADR 0024): `Cfg::primitive`, `Math`, `Bit` (integers),
  and `Rel` by default, each overlay's `OverlaySpec::primitive` replacing it (`Rel` under `limit`, nothing under the
  other restricted overlays), plus `Make` for an unvalidated wrapper (and every primitive that casts into it safely);
  the wrapper is its own `Make` friend for `of`. A declared friend only adds capabilities; no flag removes them. The
  friend protocol emits each capability trait where something uses it (a friend holding it, an operator slot dispatching
  on it, `of`), the seal where a trait or the wrapper's own friendship needs it.
- Same-type integral arithmetic and bitwise operations are controlled by `self_math` and `self_bit`, not by declaring
  the wrapper as a friend.

## Relations, derives and Copy

- Each `Rel` friend `R` gets its own `PartialEq<R>` and `PartialOrd<R>`, never one impl over a parameter, so a caller's
  own comparison with another type compiles beside them (ADR 0020). A friend type naming the wrapper's generic
  parameters bounds them on `R: Seal + Copy`; a concrete friend's on `R: Copy` alone, which a friend without `Copy`
  makes false, so rustc reports only that and skips borrow-checking the body. A declared friend's `Copy` is also
  asserted where it is declared (`zz_friend::assert_copy`), so a `Rel` friend without `Copy` fails there, even where
  nothing compares with it.
- `W == P` is the wrapper's own primitive's `Rel` friend impl. The primitive compares on the left only with
  `with = primitive_left` (off by default; ADR 0024): typekin then emits `PartialEq<W> for P` and `PartialOrd<W> for P`
  beside the friend impls, under the same comparison flags and constness (the orphan rule allows them because `W` is
  local); without the primitive's `Rel` the flag is an error. By default they are absent because an impl on a primitive
  breaks inference (`byte == "5".parse().unwrap()`, E0283) in every crate that links the wrapper's. Only the raw
  primitive gets them; another `Rel` friend may be a typekin wrapper whose own friend impls could overlap.
- `total_float` compares with itself and its `Rel` friends using [total semantics](numeric-domains.md#float-membership-and-totality),
  never a derive. No implicit or explicit `Rel` with a primitive float, and no `primitive_left`: mixed equality would
  violate transitivity through `-0.0 == +0.0`. Conversions of other `Rel` friends must preserve equality and ordering.
- Same-type comparisons are core's derives wherever typekin can derive them (`Cfg::derived_comparison`, ADR 0019),
  `derive_const` where each is const: `PartialEq`, and on integers `Eq`, where `==` is structural
  (`Cfg::structural_eq`), so constants match as patterns; `PartialOrd`, and on integers `Ord`, where ordering is too
  (`Cfg::structural_ord`: not niche storage, which encodes the value; enum storage's enum derives the same comparisons).
  The wrapper is then not its own `Rel` friend, not even when declared (`_(Self) -> Rel`), since those impls would
  overlap the derive. Generic wrappers (a derive would bound the parameters), a bitflag value type the user declares,
  and pattern storage (a pattern type has no `PartialEq`) keep comparing with themselves as a `Rel` friend; what is not
  derived is written by hand. A float has no derivable `Eq` or `Ord`, and derives `PartialOrd` only off AArch64 and ARM:
  there core's default `ge` costs instructions, so every float `PartialOrd` impl writes `lt`, `le`, `gt`, and `ge` out
  (`impls::explicit_float_order`, guarded by `test_partial_ord_asm.rs`). Text derives all four.
  In the `>=` comparison at levels `1` and `s`, the default took eight instructions instead of three on AArch64
  and eleven instead of five on ARMv7. Keep direct comparisons on those targets, including at `z`.
- Integral and float wrappers are always `Copy` and `Clone`, typekin's (ADR 0019): generated code reads
  `Self::raw(*self)`, a `Rel` friend's `Copy` is asserted, and packed values structs derive `Copy` over their fields.
  There is no `copy` or `clone` flag on them (unknown flags), and an item's own `#[derive(Copy)]`/`#[derive(Clone)]` is
  the unsupported-attribute error. `PartialOrd` needs `PartialEq` in the settlement's `REQUIRES`, like `Eq` and `Ord`.

## Text, flag and primitive conversions

- Text recognizes `Make` and `typekin` `Make` friends; it compares with itself (derived) and, by `PartialEq<str>` and
  `PartialEq<&str>`, with a string slice on its right (never mirrored: an impl on `str` reaches every `str` comparison
  in the consumer's crate), so a `Rel` friend is an error, and so is a friend without capabilities. Its `TextMake` trait
  (in a facet mode, the facet crate's `Make` and `TryMake`) has `make_text` (for `of`, panicking) and `try_make_text` (for
  `try_of`, `try_make`'s error).
- Bitflag's root grants only `Bit` for enum-left operations, without the integer implication to `Make`. Its nested
  integral friends control value operations and use integral capabilities, `Within` included.
- Float friends: `Math` implies `Make` only; `Bit` and `Rescale` are rejected. `Within` and `typekin` require an exact
  source as in ADR 0026. Primitive friends without a written conversion convert with `as` (a written one is always
  called), so `Make` may round, while `Rel` and `Math` need a lossless source. Integer primitive friends likewise:
  `Rel`, `Math`, and `Bit` need a source lossless at every pointer width (else an error at the capability), and `Make`
  from a wider one tests the value against the raw type's range before the `as` and fails on it as on an invalid value,
  never storing a truncated value.

For conversions using published domains see [Within, Rescale and typekin friends](within.md). For shared traits see [facet dispatch](facets.md).
