# ADR 0038: `typekin-facet`, shared facet traits (`with = external`)

- Status: Accepted (implemented); the 2026-12-17 revision: Accepted (implemented)
- Date: 2026-11-30 (revised 2026-12-12; 2026-12-14: `facet::within` enumeration, operators and conversions, facet
  selections; the always-present `proof` module and the `traits` feature; 2026-12-15: small and mixed benchmark
  workloads; 2026-12-17: facet traits are the default and placement keeps stable constness (ADR 0041), the nightly mode,
  `typekin-proof` the required crate with the engines compiled once, `Bounded` removed, `typekin::prelude`)
- Related: `typekin/Cargo.toml` and `typekin/src/lib.rs` (the facade and its `facet*` features), `typekin-facet/src/lib.rs`
  (`fail`), `typekin-facet/src/zz_gen_*.rs` (generated), `typekin-macros/src/zmachinery/facet/` (`base.rs`: `Facet`,
  `FACET_FAILURES`, `BaseParts`; `rows.rs`: `ROW_TRAITS`; `engines.rs`; `render/`, its `ops.rs` the protocol and
  operator traits), `typekin-macros/src/integral/cfg.rs` (`facet_forwards`, `facet_conversions`, `facet_counter`),
  `typekin-macros/src/integral/compute.rs`, `typekin-macros/src/integral/overlay.rs` (`Arithmetic`, `Slot`),
  `typekin-macros/src/integral/friend.rs`, `typekin-macros/src/zmachinery/zz_friend.rs` (`emit_protocol`),
  `typekin-macros/src/integral/cast.rs`, `typekin-macros/src/text/methods.rs`,
  `typekin-macros/src/zmachinery/zz_methods_bitflag.rs`, `typekin-macros/src/ztests/unit/t_facet_gen.rs`,
  `typekin-macros/src/ztests/e2e/fx_facet*.rs`, `typekin-macros/src/ztests/e2e/asm_case_facet_ops.rs`,
  `typekin-macros/examples/my_facet.rs`, `typekin-macros/examples/my_u32_with_facet.rs`, `justfile` (`facet-gen`),
  `xscript/facet_bench/bench.py`, `xscript/engine_bench/bench.py`, `xscript/macro_cost_bench/bench.py`,
  `xscript/facet_select_bench/` (`bench.py`, `unbundled.patch`, `markers.patch`); ADR 0003, ADR 0004, ADR 0005, ADR 0007,
  ADR 0008, ADR 0009, ADR 0010, ADR 0011, ADR 0013, ADR 0014, ADR 0015, ADR 0016, ADR 0018, ADR 0020, ADR 0021, ADR
  0022, ADR 0023, ADR 0024, ADR 0025, ADR 0026, ADR 0027, ADR 0028, ADR 0029, ADR 0030, ADR 0031, ADR 0037, ADR 0039,
  ADR 0040, ADR 0041

## Context

Generated types are self-sufficient: an expansion needs no crate but `core` (and `alloc` or `std` for text). The price
is paid per type. `typekin-macros/examples/my_nominal.rs` declares three types in 34 lines and expands to 774 lines
(`my_nominal_exp.rs`); `my_flag.rs` expands to 3713. Most of that code depends only on the raw type: the `core`
forwards, the conversions, the bitflag set algebra and text grammar, the `Within` and `Rescale` proof engines. Every
type compiles its own copy.

Operators and friend protocols are most of what such an expansion keeps once those move: the protocol and dispatch
traits are declared per type, and every operator slot holds its own body, although types differ only in how the raw
values combine, what a failure becomes, and what the result is produced as.

## Decision

### Crates

The repository is a workspace. `typekin` is the crate users depend on: it re-exports every macro of the proc-macro crate
`typekin-macros` and, with its `facet` feature, the facet crate `typekin-facet` as `typekin::facet`. A proc-macro crate can
export nothing but macros, so the path `::typekin::facet` needs the facade.

**Revised 2026-12-17 (ADR 0041).** The facet crate is the default expansion. Its traits are a required dependency of every
declaration in the default and nightly modes; `without = external` is the self-sufficient expansion and names no `typekin-facet`
item. `facet` is a default feature of `typekin` and enables its now optional `typekin-facet` dependency. `typekin-proof` is
the crate every mode requires: the domain types, the `IntKin`/`FloatKin`/`TextKin` traits, and the `Within`/`Rescale`
engines (ADR 0026). It is `no_std`, with `nightly` for const trait methods; `typekin` re-exports it as `typekin::proof`,
and `typekin-facet` as `{external_path}::proof`. `typekin::prelude` re-exports the facet prelude (with `facet`) and the three
`Kin` traits; it replaces `typekin::facet::prelude` in docs and examples.

Superseded by the revision: the default expansion stayed self-sufficient and the facet crate was opt-in; the facet traits
were never a required dependency. The feature-free module `typekin-facet/src/proof.rs` (`Published`, `Vouched`, `vouched`,
later `Voucher`; ADR 0026) said who vouches for a published domain; `typekin` always depended on `typekin-facet` with
default features off and re-exported the module as `typekin::proof`, and every other module sat behind the feature
`traits` (`facet = ["typekin-facet/traits"]`). The module moves into `typekin-proof` and `Voucher` goes away.

### Modes and placement

- `with = external` (flag `external`) on `integral` (every overlay and entry point), `float`, `text`, `bitflag`, and `packed`
  implements the facet traits at `::typekin::facet`. `external_path = PATH` names another path that provides the same items,
  re-anchored for the hidden module like every configuration path (ADR 0013).
- **Revised 2026-12-17 (ADR 0041).** The flag is on by default; `without = external` turns it off. Three modes: inline
  (`without = external`), the default (facet with stable constness), and the nightly mode (`konst = nightly` beside the
  facet, `konst_facet` below, needing `facet_nightly`). No Cargo feature changes a declaration's mode.
- **Default-mode placement (R4).** Every function that `konst = stable` makes `const` in the inline expansion stays
  inherent and inline (`Placement::Inline`); the facet crate takes only what is non-const anyway or has no inline form worth
  keeping. Today's `facet` under `konst = stable` moves the forwards, `try_map`/`map`, the counter, and the conversions
  into non-const traits; the default does not. Operators move (their `core::ops` impls forward in one call, below), and
  comparisons forward to `Compare` as below. The nightly mode moves every row to `const` facet traits. The predicates
  (`facet_forwards`, `facet_counter`, `facet_map`, `facet_conversions`, `forward_placement`, `slot_plan`, `counter_placement`) take
  these rules; ADR 0041 lists them.
- Both are wrapper-wide. Bitflag takes them on its root, which forwards them to the value type; `integral = [..]`
  rejects them (`` `external` belongs on the bitflag root, not in integral = [..] ``). `external_path` beside `without = external` is an
  error at the path: `` `external_path` requires `external`; remove `without = external` ``.

### Base traits

``` rust
pub trait Typekin: Sized {
    type Raw;
    type Error;
    type Conversions;
    const FAILURE_VALUE: &'static str;
    const FAILURE_RESULT: &'static str;
    const FAILURE_MAP: &'static str;
    const FAILURE_OVERFLOW: &'static str;
    const FAILURE_SYNTAX: &'static str;
    fn try_construct(raw: Self::Raw) -> Result<Self, Self::Error>;
    fn raw(self) -> Self::Raw;
}

pub trait Construct: Typekin {
    fn construct(raw: Self::Raw) -> Self;
}
```

- `try_construct` validates as `try_make` does and fails with its error; `raw` reads the raw value. Generated impls
  write both bodies from the storage (the shared `try_make_body` and `make_body`), never by calling the public
  functions, so the impl and the inherent function are one body and cannot drift apart.
- `Construct` exists only where `make` does: a validated type has no public panicking constructor, and the facet crate does
  not add one.
- `make`, `of`, `try_make`, and `raw` stay inherent `const fn`s (ADR 0018).
- Nothing is `#[doc(hidden)]` or named to look internal: whatever the facet crate needs from a type is a public, documented
  trait item.
- Generic code may bound on the base, group, overlay, and lossless conversion traits (and on `IntKin`, `FloatKin`,
  `TextKin` for domains, ADR 0026; `Bounded` is removed by the 2026-12-17 revision). Protocol and operator dispatch
  traits take a token the expansion alone can name. This does not rule out an impl generic over the token (below).

### Messages

- `Typekin` holds one `&'static str` constant per failure kind the facet crate panics with (`FACET_FAILURES`:
  `FAILURE_VALUE`, `FAILURE_RESULT`, `FAILURE_MAP`, `FAILURE_OVERFLOW`, `FAILURE_SYNTAX`), each the literal the inline
  code panics with (ADR 0007). Constants rather than one struct of them, for two reasons. A constant is a pointer and a
  length where it is used; a struct is materialized whole where one field is read, which an unoptimized build does with
  a `memcpy` in every function that can panic (see Evidence). And the facet crate needs no `Messages` type: each message is
  a plain `&'static str` that generic code names directly (`T::FAILURE_VALUE`).
- Facet code panics with `option.expect(Self::FAILURE_RESULT)` (and the other constants), written once as the
  facet's `fail(message) -> !`. Core formats the `&str` once, in its cold `expect_failed`; the call site passes a
  pointer, a length, and a location to one call, as `panic!("literal")` does (x86-64, `-O`), so no `Display` argument
  stays in it (ADR 0007). `Option::expect` is `const` on stable and keeps `#[track_caller]`.

### Trait groups

- One facet trait per function group (`TryMap`, `Map`, `CoreBits`, `CoreAscii`, `TryIntoPrim`, `Counter`, `CoreFloat`,
  `FloatMath`, `Text`, `TextString`, `TextEdit`, `FlagEnum`, `FlagSet`; `Bounded` until the 2026-12-17 revision), each a
  supertrait chain over `Typekin`. A trait impl brings all its methods; a group is on or off as a whole (ADR 0022).

- Overlays (ADR 0014) are marker traits with blanket impls, so a richer overlay's wrapper is also a poorer one:

  ``` rust
  pub trait Nominal: Typekin + Copy + Eq + Hash + Debug {}
  pub trait Limit: Nominal + Ord + TryMap + FromStr {}
  ```

- Moved methods are trait methods: callers bring them into scope with `use typekin::facet::prelude::*`. Lossless
  conversions and checked operators are selected individually, so each gets a single-method extension trait rather than
  one group that would enable unselected methods. The prelude is generated with the traits.

- A domain-dependent body overrides the default in the generated impl: a proven row constructs through `_proven` (ADR
  0005), a decided float query returns its constant (ADR 0004).

- What the facet crate cannot express stays inline. It builds only through `try_construct` and panics only through `fail`
  with one of the message constants, so `Map` is implemented wherever `map` exists (`facet_map`): under the `checked`
  overlay (ADR 0008) there is no `map`, and `TryMap` stands alone.

- Stays generated: the `core` trait impls on each local wrapper (orphan rule; ADR 0020). A body longer than a call
  forwards to the facet crate (unvalidated `FromStr` to `facet::parse`, an operator to its facet dispatch trait, below); a
  one-line body (`Debug`, `Hash`, formatting, `PartialEq`) stays as it is. Validated `FromStr` keeps parsing and
  validation in one body: mapping the validation result through `Option` and back to `Result` in `facet::parse` changed the
  optimized parser even at level 3 (`asm_case_error.rs`). Also generated: validation, storage, proofs and the published
  domain (`IntKin`/`FloatKin`/`TextKin` impls, ADR 0026), `FIRST`, the literal macro, and the error types.

- **`PartialOrd` forwards as the operators do.** Same-type comparisons are core's derives wherever typekin can derive
  them (ADR 0019); every other `PartialOrd` impl of a `facet` wrapper (each `Rel` friend's, the primitive's on the left
  under `primitive_left`, a same type that does not derive) keeps only `partial_cmp`, which forwards in one call to the
  facet's `Compare<Token>` (`compare_friend`, `compare_raw_left`, `compare`; a blanket impl on every `Copy`
  `Typekin`), and leaves `lt`, `le`, `gt`, and `ge` to core's defaults. A float's impls write all five methods on
  AArch64 and ARM instead, where core's default `ge` costs instructions (`explicit_float_order`, ADR 0019), and forward
  everywhere else. The `asm_case_facet_ops.rs` probes `facet ops friend ge` and `facet ops float friend ge` pin the forward.

### Lossless numeric conversions

- The macro computes exact casts once from the held API domain and pointer width (ADR 0018). With `into` enabled, each
  exact target gets `From<W> for P` containing the raw cast. The same selection supplies one associated type,
  `Typekin::Conversions`. With `without = into`, and on text, it is `facet::conversions::None`.

- `facet::Targets` has one const boolean per primitive in `Num::items()` order. `facet::Supports<P>` fixes only the slot for
  `P` to `true`; this works on stable without a generic const expression. The facet crate provides the extension impls, for
  example:

  ``` rust
  pub trait IntoU64: Typekin + Into<u64> {
      #[inline(always)]
      fn into_u64(self) -> u64 {
          <Self as core::convert::Into<u64>>::into(self)
      }
  }

  impl<W: Typekin + Into<u64>> IntoU64 for W
  where
      W::Conversions: Supports<u64>,
  {}
  ```

- `facet::conversions` names the sets `All`, `None`, and one per primitive (`U32`, `Isize`, …). The macro chooses an alias
  only if all pointer widths agree with it. Otherwise it writes `Targets<…>` once per distinct selection, gated by
  pointer width. The descriptor is a type, not a field or a runtime check. Both the aliases and their selection come
  from the same table. A hand-written `Typekin` impl specifies its own descriptor.

- A bound cannot make `W` local to the facet crate for `From<W> for u64` or `FromStr for W`. Those impls stay in the
  wrapper's crate. The facet crate owns `IntoU64`, so its blanket impl is legal. Under `facet_nightly` it is a `const impl`
  with conditional const bounds on `Typekin` and `Into`; `Supports` is only a type-level predicate. Core supplies `Into`
  from `From`; there is no second conversion impl or call back into the named method. A hand-written conversion alone
  does not enable `into_u64`. Without `external`, the inherent `const fn into_u64` does the cast and `From` calls it.

- This is independent of `TryIntoPrim` and its lossless overrides. `limit` retains its lossless methods without the
  fallible group, and bitflag values can opt into integer targets without getting float methods. Core's blanket
  `TryFrom` and `TryInto` still apply to lossless pairs.

### Selections

- A wrapper does not write one empty impl per facet trait whose defaults it takes. It writes one impl per family whose
  associated type selects them, as `Typekin::Conversions` selects the lossless names:

  ``` rust
  impl facet::TypekinCore for W {
      type Operations = facet::DefaultUnsignedCore;
  }
  impl facet::TypekinMath<Token> for W {
      type Operations = facet::DefaultIntegerOps;
  }
  ```

- `facet::CoreOps<…>` has one const boolean per trait without a token: `TryMap`, `Map`, `TryIntoPrim`, then every wrapper
  trait of `ROW_TRAITS` in table order (`CoreBits` … `CoreAsciiNonConst`). `facet::MathOps<…>` has `Unary`, `Shift`, then
  one `Checked{Op}` per row of `OPS`. The facet crate implements each trait once, for every wrapper whose selection holds
  `true` in that trait's slot and anything in the others (the equality `Grant`'s `Rights` uses, below):

  ``` rust
  impl<W, const TRYMAP: bool, /* … */> CoreBits for W
  where
      W: Typekin<Raw: num::Int> + TypekinCore<Operations = CoreOps<TRYMAP, /* … */ true, /* … */>>,
  {}
  ```

  Each blanket impl has the bounds and the constness of its trait (a `const impl` in the nightly module where the trait
  is a `const trait`), and the bodies stay the traits' defaults: only which impls exist moves, not what they compute.

- Only default impls are selected. A trait with an override (a closed row, a decided float query, a `TryIntoPrim` target
  the domain makes lossless) keeps its own impl and a `false` slot; the blanket impl requires `true`, so the two are
  disjoint.

- `MathOps` follows the routes, not the overlay: `Unary` and `Shift` where those operators compute as the facet crate does,
  `Checked{Op}` where the checked form exists (ADR 0021) and goes through the facet crate. A unary or shift proof keeps its
  inline checked method and a `false` slot. Without a `true` slot `TypekinMath` is left out.

- `TypekinMath` carries the token, as the checked extensions did, so another crate cannot select checked methods for a
  wrapper; `TypekinCore` needs none, since its traits take none and the orphan rule keeps a foreign crate from
  implementing it for the wrapper.

- Common selections have names: `MapOps`, `UnsignedBitOps`, `DefaultUnsignedCore`, `DefaultSignedCore`,
  `ValidatedFloatStdOps` (`CORE_ALIASES`) and `DefaultIntegerOps`, `DefaultSignedOps`, `CheckedFloatOps`, `ShiftOps`
  (`MathOps::ALIASES`), in `facet/rows.rs`, which the renderer and the emitter both read. Any other selection is written
  out as `CoreOps<…>` or `MathOps<…>`. An alias is a spelling, not a separate trait.

- The `core` impls on a local wrapper cannot be selected this way: `impl<W: TypekinCore> From<W> for u32` in the facet
  is E0210 (above), so `From<W> for P` stays one impl per target, each under its pointer-width `cfg`.

### Integer wrappers

- Each row trait of the primitive layer that a family forwards has one wrapper trait over `Typekin<Raw: num::X>` per
  group table it holds, so a wrapper implements exactly the groups it has: `CoreBits`, `CoreBytes`, `CoreMath`,
  `CoreWrapping`, `CoreSaturating`, `CoreOverflowing`, `CoreStrict` (over `num::Int`), `SignedCoreBits`,
  `SignedCoreMath`, `SignedCoreWrapping`, `SignedCoreSaturating`, `SignedCoreOverflowing`, `SignedCoreStrict` (over
  `num::SignedInt`), `UnsignedCoreBits`, `UnsignedCoreMath`, `UnsignedCoreMathNonConst`, `CoreAscii`,
  `CoreAsciiNonConst` (`ROW_TRAITS` in `facet/rows.rs` names them beside the primitive traits). A default method binds each
  wrapped argument's raw value, calls the primitive trait, and validates every `Self` in the result through
  `try_construct`, failing with `FAILURE_RESULT`; a row with a generated checked form gets `checked_{name}` beside it,
  `None` where the primitive function would panic (`is_zero`, `BITS`) or the result is invalid. Each moved group has all
  its checked twins; inline, generated twins follow fallibility and `checked_all` (ADR 0021).
- `TryIntoPrim` converts the raw value with `num::TryIntoPrim`; a wrapper overrides a target, at the pointer widths
  where its domain makes it lossless and the raw type does not, with the plain cast. `TryFrom` impls call it and are as
  `const` as its impl. It replaces the `try_into_*` functions wherever `try_into` is on (`facet_conversions`; the flag
  holds `TryFrom` and every `try_into_*`, ADR 0022), except on a bitflag value type, which has no float targets (ADR
  0028); they never panic, so no other setting changes their bodies.
- `Counter` holds `next`, `saturating_next`, and `checked_next`: `checked_add(1)` (failing with `FAILURE_OVERFLOW`) and
  `try_construct`. A counter whose domain runs to the raw type's maximum overrides all three with its inline bodies. It
  replaces them wherever the `counter` overlay brings them, always all three (ADR 0015).
- A closed row (a closure proof, or a structural one, ADR 0005) overrides its method and its checked form with the
  inline body, which skips validation.
- The forwards and `Counter` move only where their default bodies are the inline ones: an integer without the `checked`
  overlay (`Cfg::facet_forwards`, `facet_counter`). Under `checked` a failure is a result, so those keep the inline functions.
  A moved forward fails as the inline one does: rustc's own checks inside the primitive call stay rustc's (ADR 0009).
  Rows only the nightly module has stay inline as well.
- Bit-part accessors (`bit_access`) stay inherent `const fn`s on stable, like `raw()`: a trait method would lose stable
  constant calls. Their widths and `usize` gates stay the same, with no prelude import (ADR 0018). `precedes` (one
  comparison) and `BITS` also stay generated.

### Friend protocols

- Under `external` the protocol traits of ADR 0024 are the facet crate's, generic over the target and a token; the relation is the
  target's `Raw` (an integral's primitive, a text's owner):

  ``` rust
  pub trait Seal<W: Typekin, Token> {
      fn conversion(self) -> W::Raw;
  }
  pub trait TryMake<W: Typekin, Token>: Seal<W, Token> {
      fn try_make(self) -> Result<W, W::Error>; // default: `W::try_construct(self.conversion())`
  }
  pub trait Make<W: Typekin, Token>: TryMake<W, Token> {
      fn make(self) -> W; // default: `try_construct`, else `fail(W::FAILURE_VALUE)`
  }
  pub trait Math<W: Typekin, Token>: Seal<W, Token> {}
  pub trait Bit<W: Typekin, Token>: Seal<W, Token> {}
  pub trait Rel<W: Typekin, Token>: Seal<W, Token> {}
  pub trait Within<W: Typekin, Token>: Seal<W, Token> {
      fn make(self) -> W;
  }
  pub trait Rescale<W: Typekin, Token> {
      fn make(self) -> W;
  }
  ```

- **The token identifies the protocol.** Each protocol declares a zero-sized `Token` in the item's `const _` scope (ADR
  0024) and names it in every grant or concrete impl. Without it a downstream crate could name the exact protocol in
  `impl facet::Math<Percent> for Theirs` since `Theirs` is local. Nothing outside the scope can name the token. It is
  `pub`, as is a `produce` callback's zero-sized type: rustc checks the privacy of types in function signatures
  (`checked_add` projects `Value` through `facet::AddRhs<R, Token>`) and associated types (`Aspects::Produce`). The
  `const _` scope keeps them unnameable. A bitflag's root protocol has its own token, since the same primitive can
  be a friend of the enum and of its value type (ADR 0028).

- **What the token does not close.** A downstream type can implement a protocol for every token, for example
  `impl<X> facet::Make<Percent, X> for Theirs` with the required supertraits. It can then reach the corresponding
  constructors, or with `Math` a checked method backed by default friend dispatch. This does not grant
  `Percent + Theirs`: the operator also requires a local eligibility impl (ADR 0020). Defaults validate through
  `try_construct`; a downstream `Within` or `Rescale` impl can use only public constructors. A proof override that skips
  validation names each declared operand, never a capability that `Theirs` could supply.

- **Built-in friends.** For a wrapper `W` itself and each primitive `P` with an ordinary exact cast, the wrapper's crate
  emits a grant rather than a seal and one impl per capability:

  ``` rust
  impl facet::Grant<(Token, u32)> for Count {
      type Rights = facet::Rights<true, true, true, true, true>;
  }
  ```

  The grant supplies `Seal`. The slots select `TryMake`, `Make`, `Math`, `Bit` and `Rel` independently, after overlay
  and friend resolution. Conditional widening gates the entire grant. The facet crate implements `Seal` through `raw()` for
  the wrapper itself or an exact primitive cast, using the same per-width criterion as automatic friendship. A callback,
  range test, rounding cast, `Within`, `Rescale` or `typekin` conversion keeps the source's concrete impls; other
  sources can still use grants. Text and the bitflag root keep their own protocols.

- **Coherence.** The pair `(Token, P)` covers both arguments: a downstream crate cannot grant a foreign wrapper another
  friendship by supplying its own token or source. Facet blanket impls also require the private `Builtin<W, W::Raw>`
  conversion, implemented only for `W` and exact primitive pairs. Without it the blanket would overlap a downstream
  local source's token-generic impls. Each capability fixes its `Rights` slot to `true` by associated-type equality, not
  a marker trait on the descriptor: rustc must rule out a future upstream impl for a false slot, notably `Math` beside
  the separate same-type operator slot. The grant has no methods; the protocol impls use conditional const bounds on
  nightly.

- **Default bodies.** A friend's `TryMake` and `Make` impls are empty where the defaults can validate through
  `try_construct`. This includes automatic primitive friends gated to lossless widths. Explicit narrowing still checks
  the input before the cast. Other overrides include a `typekin` friend's implied checks (ADR 0025) and a text friend's
  `make`, which panics with its own message (`Failure::TextFriend`). Only a reporting body that calls the target's
  `_try_make` needs that helper. `Within` (`_within`, ADR 0026) and `Rescale` (`_rescaled`, ADR 0027) build without
  validation and have no default.

- **`make` only where `of` is.** Friends implement `Make` only where `of` takes them. Under the `checked` overlay they
  implement `TryMake` alone, so the type has no facet `make` that could panic (ADR 0008), and `of` takes `Within`
  friends through `facet::Within` (ADR 0024).

- Integral (every overlay), float, bitflag value types, and text (whose `TextMake` the traits replace) implement them.
  `of<T: facet::Make<W, Token>>` and `try_of<T: facet::TryMake<W, Token>>` stay inherent `const fn`s, and the comparisons with
  `Rel` friends stay generated `core` impls bounded on `R: facet::Seal<W, Token> + Copy` (ADR 0020). Standalone `friends`
  has no facet.

### Operators

- **Dispatch.** Each binary operator of `OPS` with an operand has a facet trait with the wrapper as `Self` and the
  right-hand type as a parameter (ADR 0020, ADR 0021), and one blanket impl for the default body. For example, omitting
  arithmetic and const bounds:

  ``` rust
  pub trait AddRhs<Rhs, Token> {
      type Output;
      fn add(self, rhs: Rhs) -> Self::Output;
      type Value;
      fn checked_add(self, rhs: Rhs) -> Option<Self::Value>;
  }
  pub trait MathSlots<Rhs, Token>: Aspects {
      type Add;
      type Sub;
      type Mul;
      type Div;
      type Rem;
  }
  impl<W, R, Token> AddRhs<R, Token> for W
  where
      W: MathSlots<R, Token, Add = DefaultBody>,
      R: Seal<W, Token>,
  {
      type Output = <W::Level as Level<W>>::Out<<W::Produce as Produce<W>>::Out>;
      type Value = <W::Produce as Produce<W>>::Out;
      // `self.raw()` and `rhs.conversion()`, combined by `W::Arith`, finished by `W::Level` and `W::Produce`
  }
  ```

  The inline shape moved into the facet crate, `impl<T> facet::AddRhs<W> for T`, is rejected by the orphan rule (E0210: the
  uncovered `T` comes before the local `W`); `impl<T> facet::MathSlots<T, Token> for W` is accepted.

- **Grouped slots select bodies, not operands.** `MathSlots` covers arithmetic and `BitSlots` covers `BitAnd`, `BitOr`
  and `BitXor`. Each associated type selects `DefaultBody` (the blanket above), `Override` (a concrete `{Op}Rhs` impl)
  or `Disabled` (neither). These are types, not stored flags or branches. A proof on addition, for example, need not
  change subtraction:

  ``` rust
  impl facet::MathSlots<Amount, Token> for Amount {
      type Add = facet::Override;
      type Sub = facet::DefaultBody;
      type Mul = facet::DefaultBody;
      type Div = facet::DefaultBody;
      type Rem = facet::DefaultBody;
  }
  ```

  Same-type and friend slots select independently. One header covers the friends with `Math<W, Token>` or
  `Bit<W, Token>`; generic `Self` comes through friendship. Both capabilities already imply `Seal<W, Token>`; a
  `[const] Seal` requirement stays where conversion must be const. A group with no default bodies needs no impl. Adding
  a friend changes the eligible operands, not the number of dispatch traits or `core::ops` forwards.

- **Aspects** say how a type computes, per type and never per overlay:

  ``` rust
  pub trait Aspects: Typekin {
      type Arith: Arith<Self>;     // how the raw values combine
      type Level: Level<Self>;     // what a failure becomes
      type Produce: Produce<Self>; // what the result is produced as
  }
  ```

  - `Arith` mirrors `Arithmetic` (ADR 0014): `Primitive`; `Wrapping` (`Arithmetic::PrimitiveWrapping`); `Sequential`
    (`Arithmetic::Checked`, failing with `FAILURE_OVERFLOW`); `Saturating` (clamped to the wrapper's `Saturation`
    constants `FLOOR` and `CEILING`, the accepted domain's hull at each pointer width, ADR 0016); and `Float` (the
    operator itself). Each implements, per operator, the operator without `checked` (`add`), the operator under
    `checked` (`try_add`, `None` where there is no result), and the checked form (`checked_add`, ADR 0021), which is
    `try_add` except that `Saturating` keeps core's checked arithmetic there (ADR 0016). The bitwise operators combine
    without an arithmetic.
  - `Level`: `Panics` (`Out<T> = T`; a failure panics with `FAILURE_VALUE`, as the inline `_or_panic` does, or
    `FAILURE_OVERFLOW` where there is no result, `Sequential`'s overflow) or `Reports` (the `checked` overlay, ADR 0008:
    `Out<T> = Result<T, W::OpError>`, the wrapper's `Reported` impl mapping the `Option<Raw>` as `_or_err` does, to
    itself or to the `error = Name` enum, ADR 0007).
  - `Produce` (ADR 0020): `Validated` (`Self`, through `try_construct`), `RawResult` (`produce = P`), or a zero-sized
    type the expansion declares, whose impl calls the `produce` callback.

- **Unary operators and shifts by a raw amount** have one right-hand type and need no dispatch: their bodies are the
  defaults of `Unary<Token>` (`neg`, `not`) and `Shift<Token>` (`shl`, `shr`, `checked_shl`, `checked_shr`) over the
  same aspects.

- **Domain-dependent bodies override.** A slot whose computation the domain decides beyond the aspects (a closure
  proof's `_proven` and `check_free`, ADR 0005; U3's `unchecked_*`, ADR 0011) implements `{Op}Rhs` with the inline body
  for each affected operand by name. This includes proofs affecting only the checked form. A blanket over
  `T: facet::Math<W, Token>` could overlap the facet impl (E0119) and apply a proof to undeclared operands. The concrete
  impl and the default are disjoint: the group's choice is `Override`, not `DefaultBody`, or there is no group impl at
  all. A unary operator or shift whose body the domain decides (a structural `Neg` proof) keeps its inline `core::ops`
  impl and checked method. A `checked` type with a named error also overrides its binary slots: the operator constructs
  its own error directly. Routing that through `Reports` and `op_error` instead changed the optimized control flow for
  the payload-carrying result (`asm_case_error.rs`, levels 2 and 3).

- **Saturation.** A clamped `Self` result uses its proof like any other validated slot. Revalidating the result in
  `DefaultBody` did not reliably fold: `asm_case_saturating.rs` showed a surviving failure path at level 1 and different
  multiplication code even at level 3. Under `checked`, a `saturating` type's operators stay inline: only a division
  whose divisor may be 0 has a `Result` (ADR 0016), and a `Level` is the type's, not the operator's.

- **One computation.** The facet crate's arithmetic bodies are rendered (`facet/render/ops.rs`) from `compute.rs`'s
  per-arithmetic functions, which `Maker::compute` calls as well (ADR 0020), so inline and facet operators compute
  alike.

- **Overflow checks stay the consumer's.** The arithmetic goes through core's operator traits (`core::ops::Add` …,
  `[const]` in the nightly module), whose impls inherit overflow checks from the crate that instantiates them
  (`#[rustc_inherit_overflow_checks]`), as the inline expansion's `+` does (ADR 0009). A `+` on a concrete primitive
  inside `typekin-facet` would follow `typekin-facet`'s own `overflow-checks` instead.

- **Operator syntax stays local.** The expansion emits one covered `core::ops` impl per facet binary operator with
  operands and another for its assignment where enabled (ADR 0020). A local marker on the complete wrapper type admits
  the selected operands and inherits their dispatch. A caller can add `Sub<Other<D>>` for `W<D>`, and a downstream crate
  can add `Sub<Local>` for the provider's wrapper. Open families such as `Sub<E>` for `E: Extra` can overlap the covered
  impl (E0119); inline dispatch keeps concrete impls. Comparisons, shifts and unary impls stay concrete. `Step` stays
  generated.

- **Operand-side dispatch.** For each binary operand row the facet crate supplies `ApplyAdd<W, Token>` (and its siblings) on
  `R` where `W: AddRhs<R, Token, Output = …>`. Its `apply_add(lhs, rhs)` calls that impl, including a proof override.
  The equality is the output of `W`'s `Level` and `Produce`, so an operand operator needs `Aspects` even if all its
  bodies are overrides. The local marker inherits the enabled `Apply…` traits. This direction lets rustc infer the
  dispatch from `R: __MathRhs<Self>` without a second bound per impl. The adapters have no receiver and are not in the
  prelude. They grant neither operator syntax nor a checked method on their own.

- **Checked operator names are opt-ins** (ADR 0021). Each selected facet forward is a `true` slot of the wrapper's
  `MathOps` (Selections). `checked_add<R>` calls `AddRhs<R, Token>::checked_add` and returns `Option<Value>`, not
  `Option<Output>`, including for concrete proof overrides. Shift and unary extensions forward to `Shift` and `Unary`
  where those provide the body. Inline bodies stay inherent. Selection still follows the operator and `checked_all`,
  independently of the `checked` overlay's output policy, core forwards and `Counter`.

- The prelude exports the checked extensions, not the protocol, grouped slots or dispatch traits. Method lookup infers
  the token from the wrapper impl; callers neither name nor pass it. Operators themselves require no import.

### Proof engines

**Superseded 2026-12-17 (ADR 0026, ADR 0041).** The engines move into `typekin-proof` (`within`, `rescale`), compiled
once; every mode calls them, and no expansion emits engine text. `typekin-macros` imports the same functions for its
expansion-time decisions. `facet::within`, `facet::rescale`, `facet/engines.rs`, `facet/render/engines.rs`, and the rendered
`zz_gen_engines.rs` are removed. The description below is the implemented state until then.

- `typekin::facet::within` (the `Within` subset check and its refutation messages, ADR 0026, and the enumeration that
  proves `prove` entries over `valid` callbacks, ADR 0005 E28) and `typekin::facet::rescale` (the hull of a published form
  and the linear map, ADR 0027) are `domain/within_const.rs` and `integral/rescale_const.rs`, rendered
  (`facet/render/engines.rs` into `zz_gen_engines.rs`): stable `const fn`s, the files' item comments as docs. Typekin
  compiles both files whole and emits them into inline targets as written, so one source serves the macros, the inline
  expansion, and the facet crate.
- Each file is split into parts under `// ----` headings (`facet/engines.rs`: `Part`), and a target emits the lines above
  the first heading and only the parts it calls: `within`'s messages always, the "outside `min..=max`" step for a packed
  window, the subset check (which takes that step first) where a wrapper source's form or a `typekin` friend's conjuncts
  are compared, the enumeration where `prove` lists entries over callbacks; `rescale`'s map always, its hull only for a
  wrapper source. A `Rescale` target thus emits no subset check for `__typekin_within_explain`, and a primitive-only one
  no hull helpers. The facet crate renders every part.
- The facet crate names only the public items (`subset`, `Verdict`, `refute`, `explain`, `closed`, `Op`, `Policy`,
  `Operand`, `refute_pair`, `hull`, `Hull`, `Round`, `map`, …; `facet/engines.rs` owns the table, per part); private
  helpers keep their prefixed names, which keep them apart from locals of the same word.
- A `facet` target imports the public items of the parts it calls under the names its generated code uses
  (`use ::typekin::facet::within::{subset as __typekin_within_subset, …}`) instead of the inline copy, so the proofs, their
  forcing constants, and their messages are unchanged.

### Floats

- `CoreFloat`, `CoreFloatNonConst` (`total_cmp`), and `CoreFloatUnordered` (`min`, `max`, `clamp`) hold `core_float`;
  `FloatMath`, `FloatMathNonConst`, and `FloatMathStd` hold `float_math`.
- A row trait has a gate (`Gate`) and a provider (`Provider`). A wrapper implements a gated trait only where its gate
  holds: `CoreFloatUnordered` only without `Ord`, whose methods of the same names a NaN-free wrapper has, and
  `FloatMathStd` only under `math = std` (ADR 0004). The provider is `core`'s methods, the float math
  `::core::fNN::math` has (the nightly module calls it, the stable one `std`'s methods under the facet crate's `std`
  feature), or `std`'s only (`std` feature, `facet_std` on `typekin`).
- A query the domain decides (`is_nan` of a NaN-free type) overrides its default with the constant answer, beside the
  closed rows.
- The primitive's constants are associated constants of the wrapper traits: `BITS` on `CoreBits` (`MIN` and `MAX` stay
  the domain's, inline).
- Floats use the same per-target lossless extensions and `TryIntoPrim` for the fallible group. NaN-free `Eq`, `Ord`, and
  `Hash` stay generated.

### Text

- `Text: Typekin` (every owner, no extra feature; ADR 0031) requires `as_str` and has `as_bytes`, `len`, and
  `is_empty`.
- `TextString: Text + Typekin<Raw = String>` (facet feature `alloc`, `facet_alloc` on `typekin`) requires `as_string` and
  has `capacity` and `into_bytes` (through `Typekin::raw`). `TextEdit: TextString` holds the consuming checked edits
  (`try_push` … `try_retain`, `try_remove`, `try_pop`), each rebuilt through `try_construct`, so `Raw = String` whether
  the type names `std`'s or `alloc`'s. typekin overrides `try_push` and `try_push_str` where the text checks only what
  is appended (ADR 0032: declarative validation, private field) with the inline bodies, which consume a valid `self`,
  measure the old length, and call the private `__typekin_check_from`, so the facet crate's appends cost what the inline
  ones do, with the same result and error. No facet function takes a raw `String` whose prefix it trusts: every one
  that accepts a `String` from its caller validates all of it.
- Every owner implements `Typekin` and `Text`; a `String` text also `TextString` and `TextEdit`.
- An edit at an index that is no `char` boundary, or out of range, panics inside `String`'s own method with its message,
  inline and in the facet crate alike (ADR 0009); `TextEdit` has no prechecks of its own.
- Inline and facet methods come from one table, `text/methods.rs` (`TextSite`, grouped by `TextGroup`): the inline
  instance reads the field and calls `try_make`, the facet crate's `as_str`/`as_string` and `try_construct`.
- Stay generated (ADR 0030): `is_valid`, the constraint scan, `try_make`'s body (shared with `try_construct`), `map`,
  `parsed()`, friends, published constants, `Default`/`EMPTY`, `Deref`, and `Add<&str>`, whose inline body is kept (so
  there is no `text_add` message).

### Bitflags

- The root's `with = external` and `external_path` are the value type's (`Cfg::embed_facet`): its integral impls bring `Typekin` and
  the integer traits, but not `TryIntoPrim`, which converts to `f32` and `f64` as well: the value type has no float
  conversions (ADR 0028) and keeps its own `try_into_*`. Its selected lossless `into_*` use the individual integer
  extensions. `FAILURE_SYNTAX` names its text, `{Value}: text not {Enum} names and hex bits`.
- `FlagEnum: Copy + 'static` requires `type Value`, `items`, `name`, `from_name`, and `raw`, whose bodies are the inline
  enum's, and the messages of its Serde rejections, `FAILURE_FLAG_NAME` and `FAILURE_FLAG_VALUE` (ADR 0028), and has the
  value builders (`into_value`, `all`, `inserted`, the `from_bits*`, `empty`, `all_unknown`) as defaults;
  `FlagEnumNonConst` holds `iter`, `iter_values`, and `iter_defined_names`.
- `FlagSet` (`Typekin<Raw: num::Int> + Copy`) requires `type Flag` and `const ALL` (the variants' union, which every
  mask reads) and has the set algebra (one name per method, ADR 0028), known and unknown bits, `from_name`, and
  `into_flag` as defaults, building through `try_construct` and panicking with `FAILURE_VALUE`; `FlagSetNonConst` holds
  the iterators and `contains`. The primitive layer has `bit_and`, `bit_or`, `bit_xor`, `bit_not`, `from_hex_bits`, and
  `unsigned_bits`, since operator traits are not `const` on primitives in generic code.
- `facet::flags` holds the text grammar (`format`, `parse`, `Rejection`), which `Display`, `FromStr`, and Serde call, and
  the iterators `IterItems`, `IterFlags`, and `IterValues`, the last two over raw bits.
- One table, `zz_methods_bitflag.rs`, renders the value type's inline functions, the facet crate's defaults, the grammar,
  and the iterators, so inline and `facet` bitflags cannot drift apart.
- The value type is declared with the enum's visibility (re-anchored for the hidden module, ADR 0013; ADR 0028), which
  `FlagSet::Flag`, naming the enum in a public impl, needs as well. The iterators and `contains` are no `const` methods.
  The non-const traits carry no where clauses, so each alone suffices as a generic bound.
- Stay generated (ADR 0028): the variant constants, the enum's operators, comparisons, `Not`, `Display`, Serde, and the
  literal macro. The root's friend protocol is the facet crate's (above), with the root's own token.

### Packed records

- `with = external` and `external_path` on `packed` reach the record's integral core (`Cfg::embed_facet`, shared with bitflag): it
  implements `Typekin` with `Raw` = the `repr` and `try_construct` = `try_make`'s validation (unclaimed bits, then each
  wrapper field), and no `Construct`, since a record has no raw `make`. The core has no forwarded groups, so `Typekin`
  is all `facet` adds.
- Everything packed-specific stays generated (ADR 0029).

### Serde

- The facet crate's `serde` feature (`facet_serde` on `typekin`; an optional `serde` dependency without default features, which
  Cargo unifies with the consumer's) holds `typekin::facet::serde`; a type with `with = [external, serde]` needs it. Its impls'
  bodies are one call:
  - `serialize_raw` / `deserialize_raw`: integers, floats, packed records, and bitflag values in value form; reading
    validates through `try_construct`.
  - `serialize_flag`, `deserialize_flag`, `serialize_flags`, `deserialize_flags` with `FlagRepr` (`Auto`, `Name`,
    `Value`): bitflags.
  - `serialize_text`: text of every owner, without `alloc`.
- A rejection reads as the inline impls' (ADR 0037), from `FAILURE_VALUE` and `FAILURE_SYNTAX`.
- Stays generated: a text's `Deserialize`, which validates the `String` before giving it to `try_construct` (whose error
  does not carry it).

### `Bounded`

**Removed 2026-12-17 (ADR 0023, ADR 0026).** `MIN`, `MAX`, and `DOMAIN` move into the published domain
(`<T as IntKin>::DOMAIN.min()`, `.max()`, `.text()`) in every mode; the inherent constants, `Bounded`, its renderer row,
and its impls are removed. Generic code bounds on `IntKin` or `FloatKin` instead. The text below is the implemented
state until then.

``` rust
/// The published domain of a wrapper.
pub trait Bounded: Typekin {
    const MIN: Self;
    const MAX: Self;
    const DOMAIN: &'static str;
}
```

- Implemented wherever the inherent constants are published (ADR 0023) under `with = external`: integral (every overlay),
  float, and bitflag value types with `integral = [with = domain_consts]`. Without `domain_consts` or without a domain,
  there is no impl. Generic code can then write `fn span<T: typekin::facet::Bounded>() -> (T::Raw, T::Raw)` over every such
  wrapper.
- Its impl is written from the same `DomainConsts` tokens as the inherent constants (ADR 0023), at the pointer widths
  that have bounds (ADR 0003).
- The trait's `MIN` is the same construction expression as the inherent one (`Self(…)` through the storage path), never
  `Self::MIN`: impls write their bodies from the storage, as far as constants allow. The cost is the expression emitted
  twice; it is a constant, so there is no runtime cost.
- `Bounded` is an addition, not a move: `MIN`, `MAX`, and `DOMAIN` stay inherent under `external`, and inherent items win name
  resolution, so `Type::MIN` is unaffected by the prelude import.
- It has constants only, so both facet modules declare a plain trait, and its impls are never `const impl`.

### Constness

- `konst = nightly` (ADR 0010) emits `const impl` of the facet traits (the group `konst_facet`, nightly-only). The
  facet declares them `const trait` under its `nightly` feature (`facet_nightly` on `typekin`), which such a type needs.
- Stable rejects `const trait` even in an item a `cfg` removes, so the facet crate holds each trait twice, in the generated
  modules `zz_gen_stable.rs` and `zz_gen_nightly.rs` (and the primitive layer in `zz_gen_num_stable.rs` and
  `zz_gen_num_nightly.rs`), of which `cfg` loads one.
- On stable, trait methods are not `const`: a group the facet crate provides is exactly as `const` as its impls, so it is
  `const` only under `konst = nightly`. The proof engines stay free `const fn`s.
- **Revised 2026-12-17 (ADR 0041).** `konst = nightly` beside the facet crate is the nightly mode: every row goes through a
  `const` facet trait. The default mode does not move what `konst = stable` makes `const` inline (R4), so a default
  type is as `const` on stable as a `without = external` one.
- The non-const traits (`*NonConst`, `FloatMathStd`, `TextEdit`) are never `const impl`. Text owners whose reads or
  destructor are not `const` (`Box<str>`, `Arc<str>`) rule out `konst_facet`, so their impls are not `const impl` either
  (ADR 0031).
- In the nightly module, methods taking a function take a `const` one (`[const] FnOnce + [const] Destruct`), as the
  inline functions under `konst = nightly` do.

### Generated facet code

What the facet crate holds per table row (the integer group tables, `CORE_FLOAT`, `FLOAT_MATH`, and `CORE_ASCII` rows,
`FACET_FAILURES`, the `OPS` rows and the `Arithmetic` variants, the bitflag and text tables) is rendered from the
macros' own tables by `facet/render/` and checked in as `typekin-facet/src/zz_gen_*.rs`. The unit test `t_facet_gen.rs` renders
them again and compares token streams (formatting and trailing commas aside); `just facet-gen` empties and rewrites them,
since the facet crate must compile before the test that writes it can run. A row added without regenerating fails the test
instead of silently dropping a method from `facet` types. The prelude is generated with the traits, so the hand-written
crate root names no generated item. The generated modules are never edited by hand.

### The primitive layer (`typekin::facet::num`)

- Default methods call the forwarded functions on `Self::Raw` through traits the primitives implement: `Int`,
  `SignedInt`, `UnsignedInt`, `Float`, `Ascii`, one method per forward row (`ROW_TRAITS` places each row by table, sign,
  and constness, and a unit test checks every row lands in exactly one trait), plus core's checked operators, `is_zero`,
  and the primitives' constants (`BITS`, `MIN`, `MAX`, `ZERO`, `ONE`).
- A `const impl` needs every method `const`, so rows whose primitive function is not (`carrying_*`, `total_cmp`,
  `escape_ascii`) form their own traits (`UnsignedIntNonConst`, `FloatNonConst`, `AsciiNonConst`). Rows only nightly has
  (`funnel_shl`) exist only in the nightly module.
- `TryIntoPrim` converts every primitive to every other with the bodies the wrappers' `try_into_*` use: both come from
  `integral/cast.rs`.
- Forwards call `(&self).name(..)`: method lookup then finds the primitive's own function whether it takes `self` or
  `&self`, where `self.name(..)` would find the trait's own method first.
- The layer's functions are non-generic and `#[inline(always)]`: rustc compiles them only where they are used.
- The layer has no arithmetic operator of its own: generic code adds, subtracts, multiplies, divides, and negates
  through core's operator traits, so overflow checks follow the consumer (Operators, above). The bitwise operators keep
  `bit_and`, `bit_or`, `bit_xor`, and `bit_not` (Bitflags, above).

### Features

+--------------+----------------------+-------------------------------------------------------------------------------+
| `typekin`    | `typekin-facet`         | Provides                                                                      |
+==============+======================+===============================================================================+
| (none)       | (no feature)         | `typekin::proof`: `Published`, `Vouched`, `Trust`, `vouched` (always present; |
|              |                      | superseded 2026-12-17: `typekin::proof` re-exports `typekin-proof`)           |
+--------------+----------------------+-------------------------------------------------------------------------------+
| `facet`         | `traits`             | `typekin::facet`: base, integer, float core, text reads, bitflag traits, engines |
|              |                      | (revised 2026-12-17: default-on, enables the optional `typekin-facet`; no        |
|              |                      | engines, which live in `typekin-proof`)                                       |
+--------------+----------------------+-------------------------------------------------------------------------------+
| `facet_nightly` | `nightly`            | the `const trait` modules; the float math through `::core::fNN::math`         |
+--------------+----------------------+-------------------------------------------------------------------------------+
| `facet_alloc`   | `alloc`              | `TextString`, `TextEdit`                                                      |
+--------------+----------------------+-------------------------------------------------------------------------------+
| `facet_std`     | `std` (implies       | `std`'s float methods: the float math on stable, `math = std`'s               |
|              | `alloc`)             | `FloatMathStd`                                                                |
+--------------+----------------------+-------------------------------------------------------------------------------+
| `facet_serde`   | `serde`              | `typekin::facet::serde`                                                          |
+--------------+----------------------+-------------------------------------------------------------------------------+

### Interoperation

Published constants (`WITHIN_*`, `TEXT_*`) and the proof engines' messages keep their format: `facet` and inline types
remain each other's friends and `Within` sources and targets. Revised 2026-12-17 (implemented): domains are read through
`IntKin`/`FloatKin`/`TextKin` from `typekin-proof` (ADR 0026), so types in all three modes (ADR 0041) prove from and
befriend each other.

## Evidence

The facet crate was gated on a measured gain once the integer forwards, conversions, and counter moved; the later families
followed on that result. `xscript/facet_bench/bench.py` writes N wrappers cycling through 13 shapes (`int` with and without
domains, `sequential`, `wrapping`, `circular`, `delta`, `point`, `counter`) and a `main` that uses every type through
`black_box`, twice: inline and with `with = external`. Times are medians of 5 rebuilds after touching `main.rs`, with typekin
already built (rustc 1.102.0-nightly 2026-11-29, x86-64 Linux, 32 threads); the binary is the stripped release build.

+-----+---------+-----------+---------------------+----------+-----------+-------------+-----------------+
| N   | variant | `check` s | `build --release` s | binary B | `.text` B | expansion B | expansion lines |
+=====+=========+===========+=====================+==========+===========+=============+=================+
| 50  | inline  | 0.67      | 0.73                | 339312   | 243427    | 2896005     | 76428           |
+-----+---------+-----------+---------------------+----------+-----------+-------------+-----------------+
| 50  | facet      | 0.48      | 0.55                | 339312   | 243427    | 1981681     | 52346           |
+-----+---------+-----------+---------------------+----------+-----------+-------------+-----------------+
| 200 | inline  | 2.84      | 3.09                | 343008   | 247123    | 11603871    | 305232          |
+-----+---------+-----------+---------------------+----------+-----------+-------------+-----------------+
| 200 | facet      | 2.10      | 2.32                | 343008   | 247123    | 7965581     | 209390          |
+-----+---------+-----------+---------------------+----------+-----------+-------------+-----------------+

- `facet` cuts `cargo check` by 26 to 28%, the release build by 25%, and the expansion by 31 to 32%; the binaries are
  identical, as the assembly cases show per function (`asm_case_facet_int.rs`, `asm_case_facet_kinds.rs`; ADR 0040).
- `typekin-facet` itself checks in 0.09 s and builds in 0.11 s (release), once per dependency graph: its default methods
  are generic and compile only where used.
- The gain grows with what moves: the measured crate moves only the forwards, the conversions, and the counter, and
  `sequential`, `circular`, `delta`, and `point` have no `core_*` group.

On 2026-12-15 (rustc 1.102.0-nightly 995a63205 2026-12-14, x86-64 Linux, 32 threads) the benchmark gained two workloads
beside the integer series: `small` (five declarations: an integer with a `Math` friend, a constrained `String` text that
is appended to, a bitflag, a float, a Serde integer) and `mixed` (N declarations cycling through the same five). The
`facet` variants enable `facet`, `facet_alloc`, and `facet_serde`. Cold is one `cargo build --release` in a fresh target directory,
dependencies and typekin's proc macro included; warm columns are medians of 5 rebuilds
(`bench.py --workload small --cold`, `bench.py --workload mixed 40 200 --cold`, `bench.py 50 200`).

+-----------+-----+---------+--------+-----------+------------+-----------+-------------+
| workload  | N   | variant | cold s | `check` s | release s  | `.text` B | expansion B |
+===========+=====+=========+========+===========+============+===========+=============+
| integer   | 200 | inline  | -      | 2.43      | 2.64       | 247379    | 9205777     |
+-----------+-----+---------+--------+-----------+------------+-----------+-------------+
| integer   | 200 | facet      | -      | 1.51      | 1.71       | 247379    | 4927257     |
+-----------+-----+---------+--------+-----------+------------+-----------+-------------+
| small     | 5   | inline  | 2.88   | 0.11      | 0.15       | 243155    | 356370      |
+-----------+-----+---------+--------+-----------+------------+-----------+-------------+
| small     | 5   | facet      | 2.86   | 0.08      | 0.13       | 243155    | 177189      |
+-----------+-----+---------+--------+-----------+------------+-----------+-------------+
| mixed     | 40  | inline  | 3.58   | 0.72      | 0.84       | 245219    | 2835020     |
+-----------+-----+---------+--------+-----------+------------+-----------+-------------+
| mixed     | 40  | facet      | 3.27   | 0.42      | 0.54       | 245219    | 1395537     |
+-----------+-----+---------+--------+-----------+------------+-----------+-------------+
| mixed     | 200 | inline  | 7.07   | 3.78      | 4.34       | 255011    | 14213832    |
+-----------+-----+---------+--------+-----------+------------+-----------+-------------+
| mixed     | 200 | facet      | 5.50   | 2.21      | 2.72       | 255011    | 6989085     |
+-----------+-----+---------+--------+-----------+------------+-----------+-------------+

- Every workload benefits: `facet` halves the expansion, cuts warm `check` by 27 to 42% and cold builds by up to 22% (at
  `mixed` 200), and the shipped `.text` is identical. A small consumer gains least in absolute time (0.03 s).
- The operator plan (ADR 0020, 2026-12-15) changed none of these: the same runs before it gave identical sizes and
  timings within 0.04 s.

### Covered dispatch and method opt-ins

`python3 xscript/rhs_bench/bench.py 8 --runs 3 --facet` (one group of eight `u32` wrappers per shape, four additional `u8`
sources per wrapper in `friends`) and `python3 xscript/facet_bench/bench.py 13 --runs 3` (one cycle of all overlays,
`checked_add` on validated integers). Nightly `a27f10be2`, x86-64 Linux. The original is `b0027eb5` with the same
benchmark inputs. The columns are nonblank expansion lines; every stage includes the preceding changes.

| Stage                                    | Default | Friends | Generic | Mixed facet |
| ---------------------------------------- | ------: | ------: | ------: | -------: |
| Original                                 |    7182 |   38070 |    7438 |    11209 |
| Construction cleanup, concrete operators |    6934 |   37534 |    7166 |    10801 |
| Covered operators                        |    5926 |   28398 |    6158 |    10026 |
| Grouped slots                            |    5990 |   28718 |    6190 |    10118 |
| Lossless extensions                      |    5734 |   26798 |    5934 |     9690 |
| Checked extensions                       |    5454 |   25398 |    5654 |     9360 |

Grouping alone adds lines for the associated types. It reduced the four-friend expansion from 1212155 to 1205979 bytes
but increased the mixed expansion from 422836 to 424519 bytes: a restricted group still spells out disabled rows. Across
the complete change the four-friend expansion went from 1535635 to 1075211 bytes and the mixed one from 457617 to 394792
bytes. Mixed inline went from 17264 to 17067 lines in the construction cleanup and stayed there.

On the four-friend workload, median warmed `cargo check` / release build times went from 0.37 / 0.40 s to 0.28 / 0.31 s.
A second mixed run in reverse stage order (seven rebuilds per stage) measured 0.139 / 0.175 s original, 0.135 / 0.169 s
covered, 0.131 / 0.164 s grouped and 0.127 / 0.158 s final. These are small samples, not a speedup guarantee. Release
`.text` was unchanged at every stage: 241811 bytes for default and generic, 241859 for friends and 242867 for mixed,
inline and facet. The optimized and unoptimized operator probes in `typekin-macros/src/ztests/e2e/test_facet_asm.rs`
check the emitted instructions separately.

### Facet selections

`python3 xscript/facet_select_bench/bench.py 16 128 --runs 6 --cpu 10` on `debe54b`, which introduced the selections (rustc
1.102.0-nightly `a27f10be2` 2026-12-13, x86-64 Linux, rustc pinned to one core). Three typekin trees, each with its
facet regenerated: `current`; `unbundled`, the emitter before the selections, one empty impl per trait
(`unbundled.patch`); `markers`, one marker trait per common operator selection (`markers.patch`, below under Rejected
alternatives). The workloads are library crates of N wrappers, one function per wrapper calling its facet methods:
`default`, N `integral(with = external)` over `u32`; `mixed`, cycling `u32` and `i32` integrals, a validated `f64` `float`,
and a `wrapping` `u16`. Numbers are rustc's own process (cargo runs the script as `RUSTC_WRAPPER`, which waits on rustc
with `wait4`): medians of 6 runs that build every variant in rotating order, and the change against `current` is the
median of the per-run ratios.

| Case                    | `current` ms |   MiB | `unbundled` time | memory | `markers` time | memory |
| ----------------------- | -----------: | ----: | ---------------: | -----: | -------------: | -----: |
| `typekin-facet` check      |        172.5 | 204.4 |           −6.32% | −0.82% |         −0.64% | +0.55% |
| `default`, 16, check    |        157.6 | 185.4 |           +0.64% | +0.92% |         −0.03% | +0.05% |
| `default`, 16, release  |        202.3 | 198.8 |           −2.15% | +0.54% |         −1.00% | −0.42% |
| `mixed`, 16, check      |        160.0 | 186.6 |           +0.58% | +2.35% |         −0.42% | +0.63% |
| `mixed`, 16, release    |        208.9 | 205.7 |           −1.77% | +1.22% |         −1.32% | −0.94% |
| `default`, 128, check   |       1306.4 | 510.8 |           +0.48% | +1.61% |         −0.04% | +0.01% |
| `default`, 128, release |       1664.0 | 561.0 |           −3.15% | +1.04% |         −0.85% | +0.19% |
| `mixed`, 128, check     |       1298.0 | 476.3 |           +0.80% | +8.82% |         −0.09% | −0.47% |
| `mixed`, 128, release   |       1667.2 | 516.5 |           −1.18% | +8.18% |         −0.65% | −0.40% |

The expansions, in non-blank lines of `-Zunpretty=expanded` (`current` / `unbundled` / `markers`): `default` 16, 9782 /
9974 / 9798; `mixed` 16, 9738 / 9882 / 9739; `default` 128, 78326 / 79862 / 78454; `mixed` 128, 77960 / 79112 / 77996.

- Memory is the gain. The per-trait impls cost rustc up to 9% more peak memory where many wrappers of different shapes
  share a crate (`mixed`, 128: 518.5 MiB against 476.3 for `check`, 559.1 against 516.5 for the release build), 1 to 2%
  elsewhere. Fewer impls do not make compilation faster: `check` time is within 1%, the release build is 1 to 3% slower
  with the selections, and `typekin-facet` itself checks 6% slower, once per dependency graph, for its blanket impls.
- The marker traits are within noise of the selections in time and memory.
- The optimized code is unchanged. Before the change, a throwaway crate of the `asm_case_facet_*.rs` probes and 21 more,
  one per moved trait and operator (nothing in the repository reproduces those 21), compiled to identical instructions
  and relocations, symbol by symbol, at opt-levels 1, 2, 3, s, and z with the per-trait impls and with the selections.

### Operators and protocols

`typekin-macros/examples/my_u32_with_facet_exp.rs` (1876 lines; one `u32` wrapper with primitive and callback friends) held
113 lines of protocol and `{Op}Rhs` declarations, about 95 lines of protocol impls, and about 790 lines of `{Op}Rhs`
impls with their `core::ops` forwards, about 400 of which were the per-operand forwards.

Three throwaway prototypes (rustc 1.102.0-nightly `e25a27c` 2026-12-10, LLVM 23.1.7, x86-64 Linux; a facet crate and a
consumer crate each; nothing in the repository reproduces them):

- **Typing.** The dispatch with the wrapper as `Self` passed the orphan rule; a facet impl over a marker beside an
  expansion's override with another `Output` passed coherence; `Level::Out<T>` carried `Self`,
  `Result<Self, Option<Raw>>`, and the raw result; `const` items evaluated a `Reports` sum (`Err(Some(110))`) and a
  `Saturating` one (`Sat(100)`); `Make` and `TryMake` compiled as `const trait`s. The protocol, the token, and an
  override compiled on stable as plain traits.
- **Assembly.** `+` for each arithmetic and level, with the same type and a `u16` friend on the right, against the
  inline expansion's shape (`Add<R>` → `{Op}Rhs` → body → `_or_panic`), at opt-levels 0, 1, 2, 3, s, and z with overflow
  checks off and on, compared per function with labels and symbols normalized (and `-Zmerge-functions=disabled`, which
  only kept the throwaway's identical probes apart):
  - At 1, 2, 3, s, and z no call but a panic remained, except one: at z with overflow checks on, core's
    `<u32 as Add>::add` stayed a call (it is `#[inline]`, not `#[inline(always)]`).
  - `Wrapping` and `Saturating` matched at every level from 1, and so did `Primitive` with checks off; with checks on
    the instructions matched and the cold panic blocks were ordered differently.
  - `Sequential` and `Reports` differed in instruction selection with equal counts, except `Reports` at 2 and 3: 10
    instructions against 13. Two causes. The validation's shape: a `match` on `try_construct` reversed a range test
    against `if valid { return … }`; with the same shape on both sides `Sequential` matched at 1, s, and z. And rustc's
    MIR inliner, which runs only at opt-levels 2 and 3 without incremental compilation, costs `#[inline(always)]`
    callees as well, charges 25 for every call it cannot resolve in a generic body, and inlines below a threshold of 30
    into an `#[inline(always)]` forwarder and of 50 or 100 elsewhere (rust-lang/rust at `e25a27c`,
    `compiler/rustc_mir_transform/src/inline.rs` lines 53–58, 369–375, and 438–441;
    `compiler/rustc_mir_transform/src/cost_checker.rs` line 7). The facet crate's generic bodies exceed it and reach LLVM
    uninlined, where the inline expansion's are inlined first; with `-Zinline-mir=no`, or both thresholds at 10000, the
    differences at 2 and 3 vanished.
  - At 0 LLVM's always-inliner removed every layer but nothing cleaned up: the facet crate's probes had about twice the
    instructions (`Sequential` 114 against 59), and reading one field of the former `MESSAGES` struct copied the struct
    with `memcpy`.
- **Overflow checks.** With `+` through `core::ops::Add` the consumer's setting decided (consumer on, facet off: the
  overflow panicked; consumer off, facet on: it wrapped). A `+` on `u32` written in the facet crate followed the facet crate's
  setting: with the consumer's checks on and the facet crate's off, the overflow panic was gone.
  `#[rustc_inherit_overflow_checks]` on that method restored the consumer's setting and stayed inlined at z.

The original `typekin-macros/src/ztests/e2e/asm_case_facet_ops.rs` comparisons used the same toolchain, each probe against
the facet crate's shape written by hand (`Option::expect` with the `FAILURE_*` text):

- Same-type and friend `+`, `checked_mul` through the inherent form, `Wrapping` `-`, `Sequential` `+`, `Saturating` `-`
  (against the clamp alone, without a validation), float `+`, and `produce = u8` match at opt-levels 1, 2, 3, s, and z
  on x86-64, and at 3 on AArch64; at 0 at least one differs (the negative control).
- `Reports` `+` matches at 1, s, and z and is not longer at 2 and 3 (the MIR inliner, above: a `cmov` where the
  hand-written code branches).
- `<<` over `-100..=100` is not longer at every level: LLVM tests the complement of the range (`v - 101 <= 0xff36`)
  where the hand-written check tests the range (`v + 100 >= 201`), whichever of `if valid { return … }` or a `match` on
  a `Result` it is written as.
- A friend slot whose checked form a proof decides overrides its `{Op}Rhs` with the inline body, so its operator panics
  through the inline `core::panic!` rather than the facet crate's `fail`; the case measures plain slots only.

### Proof engine parts

Emitting only the engine parts a target calls (above) was measured with `xscript/engine_bench/bench.py`: a library crate
of 100 targets per shape beside one wrapper source `Src(u8)` (`domain = 1..=50`), each shape declared in the script's
docstring. `cargo check` is the least of 3 runs after touching `lib.rs`, with typekin already built; the expansion is
`expandem --fix` of typekin's macros. Before is `3a7f03d` (the base of the change), after the change; rustc
1.102.0-nightly (cb1dc3302 2026-12-11), x86-64 Linux, 32 threads.

+---------------------+------------------+-------+--------------------+----------+--------------+--------+
| shape (N = 100)     | `check` s before | after | expansion B before | after    | lines before | after  |
+=====================+==================+=======+====================+==========+==============+========+
| `within_wrapper`    | 2.81             | 2.78  | 10184478           | 10184478 | 248685       | 248685 |
+---------------------+------------------+-------+--------------------+----------+--------------+--------+
| `within_refine`     | 2.74             | 2.38  | 9130007            | 8264407  | 229788       | 210988 |
+---------------------+------------------+-------+--------------------+----------+--------------+--------+
| `rescale_wrapper`   | 3.00             | 2.85  | 10642008           | 9909808  | 258785       | 242285 |
+---------------------+------------------+-------+--------------------+----------+--------------+--------+
| `rescale_primitive` | 2.54             | 2.43  | 9387448            | 9254248  | 230585       | 226685 |
+---------------------+------------------+-------+--------------------+----------+--------------+--------+
| `packed`            | 0.87             | 0.67  | 2333568            | 1776878  | 53585        | 42185  |
+---------------------+------------------+-------+--------------------+----------+--------------+--------+

- A target comparing forms (`within_wrapper`) still emits every part. A `refine` proof keeps the message helpers only
  (−9% expansion), a `Rescale` target from a wrapper drops the subset check (−7%), one from a primitive the hull helpers
  (−1%), and a packed record with a wrapper field keeps only the outside step (−24% expansion, −23% `check`).
  Differences in `check` time below 0.1 s are noise.

### Inline engine source

An inline target's copy of an engine (`Engine::inline`) is lexed and stripped of `pub(crate)` once per thread and kept
as text (a token stream is only valid inside the macro call that made it); each target parses that text. Measured
2026-12-12 with `xscript/macro_cost_bench/bench.py --runs 5 --cases within100` (one `Src(u8)` with `domain = ..=100` and
100 `u16` targets with `friend = _(Src) -> Within`; best of 5 of `touch` and
`cargo +nightly rustc --profile check -- -Ztime-passes`, dependencies built, proc macro unoptimized as in the `dev`
profile; rustc 1.102.0-nightly (cb1dc3302 2026-12-11), x86_64-unknown-linux-gnu), against the same tree with
`facet/engines.rs` as on `wt/base10` (commit `3a7f03d`): `macro_expand_crate` 1.04 s → 0.99 s, `cargo check` 3.05 s → 2.99
s, about 0.5 ms per target. The emitted tokens are unchanged.

## Rejected alternatives

- **A hidden `#[doc(hidden)] fn __or_panic`** as the facet crate's panicking hook: the facet crate's requirements are public
  API, not internals.
- **A required `fn panic_invalid(Failure) -> !`**: a function per type where data (the message constants) suffices, and
  not usable in `const` on stable.
- **`const MESSAGES: Messages`, one struct of the messages.** Implemented first and replaced: reading one field of a
  struct constant materializes the struct, which an unoptimized build does with a `memcpy` in every function that can
  panic (see Evidence), and the struct is a facet type that exists only to hold six strings.
- **`MESSAGE_*`, `ERROR_MESSAGE_*`, or a `__` separator** for the constants. They are public items of `Typekin`, so they
  take typekin's term: `FAILURE_*` after the `Failure` rows they hold (ADR 0007). "Error" names the error types
  (`Typekin::Error`, `error = Name`), which these panic texts do not belong to, and Rust has no `__` separator: it reads
  as a typo or as an internal name.
- **`panic!("{}", msg)`, `Result::expect`, or `unwrap` in the facet**: the first keeps a `Display` argument at every
  call site, the others carry the value (ADR 0007).
- **A hand-written facet, or `macro_rules!` in it**: two copies of every table, or macros written only to cut
  repetition.
- **Generating the facet crate in a build script**: the tables live in a proc-macro crate, which exports nothing else, and a
  build script adds to every user's build.
- **Traits per overlay**: overlays are flag presets, and root `with`/`without` moves single groups; the overlay traits
  are blanket marker traits over the group traits instead. The operator aspects are no overlays: one type per
  `Arithmetic`, which several overlays select (`sequential` and `counter` both `Sequential`), per level, and per output.
- **The inline dispatch moved into the facet** (`impl<T: Math + Seal> facet::{Op}Rhs<W> for T`, the right-hand type as
  `Self`): the orphan rule rejects it in the consumer's crate (E0210, the uncovered `T` comes before the local `W`). The
  wrapper is `Self` instead.
- **Facet protocol and operator traits without a token.** The orphan rule accepts `impl facet::Math<W> for Theirs` and
  `impl facet::AddRhs<Theirs> for W` in any crate (a local type among the parameters, no uncovered parameter before it),
  which would add friends to another crate's type and extend its `checked_{op}`.
- **The seal trait as the token.** A generic parameter is a type; the token is a zero-sized type, and the seal stays a
  trait (`facet::Seal<W, Token>`).
- **Facet operator bodies with a fixed `Self` output** (the first prototype). A default body cannot build an
  associated `Output`, which the `checked` overlay and `produce` change; overrides would have kept the inline bodies of
  every `checked` type and every `produce`. The level and produce aspects carry the output instead.
- **A concrete `+` in the primitive layer** (`Int::plain_add`, `#[inline(always)]`). Inlined at every opt-level, but
  rustc decides overflow checks in the crate that holds the `+`, so `typekin-facet`'s setting would replace the consumer's
  (see Evidence). `#[rustc_inherit_overflow_checks]` fixes that, but it is an internal attribute (`rustc_attrs`) the
  stable module cannot use; correctness on both modules wins over the call that core's `#[inline]` impl can leave at
  opt-level z.
- **Inherent forwards for facet `checked_{op}` and `into_*`.** Initially retained to avoid an import and, for lossless
  conversions, preserve stable constant calls. Individual trait opt-ins let the facet crate share the bodies without
  enabling unwanted methods. The checked trait carries the token, so users need only the import. A blanket extension
  over every `Into<P>` would also enable names for user-written conversions.
- **Moving NaN-free `Eq`, `Ord`, and `Hash` into the facet**: their bodies are a comparison or two, as `Debug`'s and
  the integers' are, so a forward gains nothing.
- **`Text` requiring `as_string(&self) -> &String`, behind the `alloc` feature**: implemented first; `Box<str>`,
  `Arc<str>`, and `&'static str` owners hold no `String` (ADR 0031), so the reads split into `Text` (`as_str`, no
  feature) and `TextString`.
- **A facet `Add<&str>` for text** (with a `text_add` message row): the inline body is kept, so no message row is
  needed.
- **Index prechecks in `TextEdit` with typekin's message** (a `FAILURE_TEXT_INDEX` constant, switched by an associated
  `const STRICT`): they belonged to an enforcement level that prechecked rustc's and `String`'s failures, which ADR 0009
  rejects; `String`'s own panic already names the failure.
- **`const` bitflag iterators and `contains`**: the inline versions are not `const` either.
- **The bitflag value type `pub` under `external`**: `FlagSet::Flag` names the enum in a public impl, so the value type takes
  the enum's visibility.
- **`Bounded` as a `const trait`**: associated constants are usable in `const` contexts without it; a `const trait`
  would only split the modules for nothing. Superseded 2026-12-17: `Bounded` is removed.
- **`Bounded`'s constants as references (`const MIN: Self = Self::MIN;`)**: compiles, but couples the impl to the
  inherent name; a chosen name, or a pointer width where the inherent constant is absent, would resolve to the trait's
  own constant and cycle. Superseded 2026-12-17: `Bounded` is removed.
- **A facet crate named `typekinrt` or `typekiner`**: the path would not match the crate's name.
- **One empty impl per facet trait** (`impl facet::CheckedAdd<Token> for W {}`, `impl facet::CoreBits for W {}`, …), the
  first form (`unbundled.patch`): eighteen impls on a default `u32` wrapper where two do, and up to 9% more peak memory
  in rustc (Evidence).
- **A marker trait per common selection** (`TypekinMathDefaultIntegerOps<Token>`, …, `markers.patch`). Blanket impls
  keyed on two marker traits overlap (E0119: rustc does not rule out a type implementing both), so each marker needs a
  token tag of its own (`TypekinMath{Name}Token<Base>`) and the wrapper's token becomes that tag; a selection outside
  the list falls back to per-trait impls, so one fact gets two spellings. It measured within noise of the selections.
- **The `core` impls on a wrapper through a selection** (`impl<W: TypekinCore> From<W> for u32`): E0210, the uncovered
  `W` comes before any local type (Lossless numeric conversions).
- **The proof module inside `typekin-facet`** (`typekin-facet/src/proof.rs`, always a dependency of `typekin`): ties a
  cross-version type to the fast-moving facet, so cross-version proofs become E0308, and the inline mode could not
  prove. Replaced 2026-12-17 by `typekin-proof` (ADR 0026).
- **Engines emitted verbatim per target, with a rendered `facet::within` copy** (before 2026-12-17): duplicated text and
  compile cost per target, and `__` locals to survive caller globs. The engines are compiled once in `typekin-proof`.
- **Inline as the default mode** (the opt-in facet above, before 2026-12-17): too much code per type and slower
  compile times for every user who does not opt in (gate M, ADR 0041).
- **The facet default moving stable-const functions into non-const traits** (`facet` under `konst = stable` as
  implemented): silently loses stable constness for every default user; default-mode placement keeps them inline (ADR
  0041, ADR 0010).
- **Inherent `MIN`/`MAX`/`DOMAIN` and the `Bounded` trait** (before 2026-12-17): now the domain's accessors (ADR 0023).

## Consequences

- With `external`, a type's expansion shrinks to its domain-dependent part plus trait impls; the shared code compiles once in
  `typekin-facet`. From the 2026-12-17 revision this is the default; `without = external` opts out (ADR 0041).
- Import `typekin::facet::prelude::*` (from the revision, `typekin::prelude::*`) or the relevant extension for moved
  methods, including `checked_add` and `into_u64`. These trait methods are `const` only with `konst = nightly` and
  `facet_nightly`; moving lossless names gives up stable constant calls, which the default mode of the revision does not do
  (ADR 0041). Operator syntax, standard conversions, `raw()` and bit-part access need no facet import. The last two
  remain `const` on stable.
- Panics in facet code go through `fail`, an `Option::expect` on `None`; assembly comparisons of `facet` cases compare
  against the same.
- Overlay marker traits keep the overlay's name. A moved forward group includes every checked twin; one `TypekinCore`
  and one `TypekinMath` impl select the moved groups and the checked operator names (a selection type, not an impl per
  trait); one conversion descriptor selects the lossless names. Generic code can require, for example, `T: facet::IntoU64`.
- Every facet change is a table change in `typekin-macros` followed by `just facet-gen`; the e2e `fx_facet*` modules check
  the same behavior with and without `external` (ADR 0039).
- Grouped choices share dispatch headers, not proofs. A facet binary operator has one covered forward instead of one
  per operand; this trades support for open caller-defined operand families for fewer impls as friends are added. Inline
  operators keep their concrete forwards.
- A `facet` operator passes four inlined layers (the `core::ops` impl, `{Op}Rhs`, `Arith`, the primitive). Optimized it is
  erased, but rustc's MIR inliner leaves the facet crate's generic bodies to LLVM at opt-levels 2 and 3, so a pair can
  differ from the raw code in instruction selection without being longer (ADR 0040); unoptimized it has about twice the
  inline expansion's instructions; at opt-level z with overflow checks on, core's `Add::add` can stay a call.
