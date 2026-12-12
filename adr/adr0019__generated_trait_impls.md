# ADR 0019: Generated trait impls and function attributes

- Status: Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-12)
- Related: `typekin-macros/src/integral/impls.rs` (`make_partial_ord`, `partial_ord_body`, `make_eq`, `make_debug`,
  `make_as_ref`, `Maker::plan_step`, `make_range`, `step_direction`), `typekin-macros/src/integral/cfg.rs`
  (`Cfg::structural_eq`, `derives_copy_clone`, `Cfg::settle_step`), `typekin-macros/src/integral/compute.rs`
  (`step_or_panic`), `typekin-macros/src/zmachinery/zz_lib.rs` (`FnAttrs`, `repr_transparent`, `check_attributes`),
  `typekin-macros/src/text/maker.rs`, `typekin-macros/src/bitflag.rs` (`flag_format_body`),
  `typekin-macros/src/ztests/e2e/test_integral.rs` (`structural_eq`, the `step_*` tests); ADR 0004, ADR 0008, ADR 0009,
  ADR 0010, ADR 0012, ADR 0014, ADR 0016, ADR 0020, ADR 0022, ADR 0024, ADR 0028, ADR 0040

## Context

Every wrapper gets a fixed set of standard trait impls for comparing, hashing, formatting and stepping it with itself.
Each must cost nothing over the raw type, work under `konst` and with generics, and print usefully. Several of these
choices look like simplifiable boilerplate; this records why they are not. The impls against other right-hand types
(operators, and comparisons with `Rel` friends) are ADR 0020; float `Eq`/`Ord`/`Hash` totality is ADR 0004.

## Decision

### Comparison and hashing

- **`PartialOrd` writes `lt`/`le`/`gt`/`ge` explicitly** beside `partial_cmp`, each forwarding to the raw operator, for
  every kind (integer, float, friend, primitive on the left), not only floats (`partial_ord_body`).

- **`Eq` is a hand-written empty impl**, not `#[derive(Eq)]`: a derive cannot emit `const impl` under `konst`, and it
  would bound the generic parameters (`make_eq`).

- **Same-type `PartialEq` is derived** (`Cfg::structural_eq`), `derive_const` where `==` is const, so that the type's
  constants match as patterns: Rust accepts a constant pattern only for a type whose `PartialEq` is derived
  (`StructuralPartialEq`).

  ``` rust
  match status {
      HUB_STATUS_OK => "ok",
      HUB_STATUS_TIMEOUT => "timeout",
      _ => "other",
  }
  ```

  The wrapper is then not its own `Rel` friend, not even when declared (`_(Self) -> Rel`): coherence accepts the derive
  beside the friend impls because the private `Rel` is known not to hold for it (ADR 0024). Same-type `PartialOrd` is a
  separate hand-written impl with the explicit methods above. The derived `eq` compares the stored field, which is the
  raw value for every storage.

- **Where typekin cannot derive it**, the wrapper compares with itself as one of its own `Rel` friends: a generic
  wrapper (the derive would bound the parameters), a bitflag value type the user declares, `Wrapping` storage under a
  const `==` (`Wrapping`'s `PartialEq` is not const), and pattern storage, whose field has no `PartialEq` (ADR 0012).

- **`Copy` and `Clone`** are derived except on a generic wrapper (a derive would bound the parameters) and on pattern
  storage (ADR 0012); there typekin writes them by hand.

- **`Ord`** compares through `partial_cmp`; a float's is generated only where it is NaN-free and compares without a
  panic path (ADR 0004). **`Hash`** hashes the raw value (a float's per ADR 0004).

### Formatting

- **`Debug` prints the type name**: `Foo(42)`, `Foo("abc")` (`debug_tuple`). User rule: "a `Foo(42)` must not only print
  `42` it must print `Foo(42)`."
- **`Display`** is off by default for integral, float and bitflag (`with = display`), and on by default for text. A
  bitflag enum displays its flag name; a bitflag value displays its set flags' names joined by `|`, then the leftover
  bits in hex (`"Read | Write | 0x8"`, `flag_format_body`), the grammar its `FromStr` parses (ADR 0028).
- `Binary`, `Octal`, `LowerHex` and `UpperHex` (`fmt_binary`, `fmt_octal`, `fmt_hex_lower`, `fmt_hex_upper`) forward to
  the raw value on integers; the exponent formats (`fmt_exp_lower`, `fmt_exp_upper`) are opt-in for integers.

### Defaults and layout

- Each impl is a trait flag (ADR 0022 owns how flags opt out): integral and float have `clone`, `copy`, `debug`, `hash`,
  `partial_eq`, `eq`, `partial_ord`, `ord`, and `as_ref` (`AsRef` of the raw value where the storage lends one, ADR
  0012) on; text has `clone`, `debug` and `hash`, and no `copy` flag; bitflag has `debug` and `hash`, and its enum
  always derives `Clone` and `Copy` (ADR 0028). `Eq` needs `PartialEq`, and `Ord` needs `PartialOrd` and `Eq`: one
  whose required trait is off drops, and is an error where a `with` asks for it (ADR 0022).
- **Every wrapper is `#[repr(transparent)]`**, and no flag turns it off; a bitflag enum's `#[repr]` is the required
  `repr = Type` (ADR 0028). An item's own `#[repr]` is an error ("typekin writes the item's `#[repr]`"; ADR 0022).

### `Step`

- **The `step` profile** (ADR 0014) emits the unstable `core::iter::Step`, even with `konst = none` (ADR 0010); nothing
  else does. It is a modifier like `checked`: it selects no arithmetic and stands beside any profile in a list. A
  fixed-profile macro takes no `profile`, so a counter that steps is written with `integral`:

  ``` rust
  #[typekin::integral(profile = [counter, step], with = nightly)]
  pub struct Index(u32);
  ```

- It is an error at its name without `with = nightly` (ADR 0010), beside a circular profile (wraparound breaks `Step`'s
  successor laws), on a float, and beside `checked` where a step can fail (`Cfg::settle_step`, below); at the first
  callback beside `valid` callbacks; and at the domain where the accepted domain is not one interval at every pointer
  width (`Maker::plan_step`). `Wrapping` storage is allowed.

- **Over one interval** the raw steps between two valid values are all valid, so `steps_between` forwards to the
  primitive's. `forward_checked` and `backward_checked` take the primitive's checked step through `Maker::compute`
  (`OpRef::Step`) and validate it: `None` past the domain. The `_overflowing` pair takes the primitive's overflowing
  step and, on a validated type, clamps it to the domain's hull with the flag set where it overflowed or left the
  domain: it saturates, which keeps `Step`'s fold invariant.

- **`forward` and `backward` are overridden** too (`OpRef::StepOrPanic`), stepping as the profile's arithmetic does:
  `int` follows the primitive's `Step` (a panic under `overflow-checks`, a wrap otherwise; ADR 0009), the wrapping
  profiles wrap, `sequential` panics with typekin's `Overflow` message in every build, and `saturating` stops at the
  domain's ends (ADR 0016). A result outside the domain then fails validation as an operator's does. This replaces
  core's default `forward`/`backward`, which always panic.

- `Step` fixes the outputs of `forward` and `backward` to `Self`, so a step that can fail has no form under the
  `checked` profile (ADR 0008): `step` beside `checked` is an error for checked and primitive arithmetic, and for the
  wrapping profiles on a validated type. A `saturating` step and an unvalidated wrapping step cannot fail.

### Function attributes

- **`#[inline(always)]`** on generated helpers, methods and trait methods, `Binary`/`Octal`/`LowerHex`/`UpperHex` `fmt`
  included. Exception: integral `Debug::fmt` has no inline attribute ("Except for debug, inline fmt"; no reason
  recorded). Deviations from that exception: text `Debug::fmt` is `#[inline(always)]`, bitflag's value `Display::fmt` is
  `#[inline]`, and the bitflag enum uses `#[derive(Debug)]`.
- **`#[track_caller]` and `#[must_use]` follow one rule** (`zz_lib::FnAttrs`), never a per-function choice, derived from
  the form, its `Body` and its `Translation` (ADR 0020):
  - `#[track_caller]` on every generated function and trait method whose body can panic, so the panic names the caller's
    line: the computation panics (rustc's overflow, division and shift checks, `sequential`'s panic, a forward row's
    `panics` column), the translation is `Unwrap`, validation panics, or the storage write tests for zero; transitively
    over generated callers, since the location passes only through an unbroken chain. A proof's `debug_assert!` does not
    count, and an unvalidated type loses the attribute where nothing can panic.
  - `#[must_use]` on every inherent function that returns a value, unless the return type is itself `#[must_use]`
    (`Result`, `impl Iterator`). Trait methods are the trait's to mark.

## Evidence

- `PartialOrd` with core's default `ge` (through `partial_cmp`) costs 3→8 instructions on aarch64 and 8→15 on armv7 at
  O1/Os/Oz, the embedded and `no_std` levels; the explicit methods are identical to the raw comparison on all four
  assembly targets (ADR 0040). For floats LLVM does not fold `partial_cmp` back into one comparison.
- Marking `Result`-returning functions `#[must_use]` as well, measured on expanded examples, raises
  `clippy::double_must_use`.

## Rejected alternatives

- **Default `PartialOrd` methods through `partial_cmp`.** Costs instructions at the small opt-levels (Evidence).
- **Explicit methods for floats only.** "One shape; protects ints from future LLVM changes."
- **`#[derive(Eq)]`.** Not const-capable; adds generic bounds.
- **Same-type comparison only as the wrapper's own `Rel` friend** (one generic `impl<T: Rel> PartialEq<T>` covering
  `Self`). Implemented first and replaced for non-generic wrappers: a downstream crate had to guard `HUB_STATUS_TIMEOUT`
  instead of matching it, since only a derived `PartialEq` makes a constant a pattern.
- **`Debug` printing only the raw value** (text printed `"abc"`). Rejected by the user rule above.
- **Unconditional `Clone` and `Copy`.** Implemented first; they became opt-out flags like `Debug` and `Hash` ("same way
  copy is implemented"), so a caller can supply or drop each one.
- **A `repr` flag** letting the item write its own `#[repr]`. Every wrapper has the same layout contract instead (ADR
  0022).
- **`Display` opt-in for text too.** Text is default-on with an opt-out; no further reason recorded.
- **Bitflag value `Display` exactly as the underlying integer** (padding, `#x`, `b`, `o`, checked on all 12 reprs; a
  user request). Implemented first and reversed to flag names plus hex leftovers; no reason recorded for the reversal.
  `raw()` with integer formatting gives the integer's form.
- **Core's default `Step::forward`/`backward`.** They always panic, whatever the profile's arithmetic.
- **A `range` trait flag** (`with = range`) for `Step`, beside the other trait flags. Implemented first: its feature
  gate was a second opt-in that rustc, not typekin, reported missing. The nightly-only output is behind one flag (ADR
  0010), and `Step` is asked for by profile, which fails at expansion where the type cannot step.
- **`with = nightly` alone adds `Step` wherever a type can step.** Tried first: a type that could not step got none
  silently, and every nightly type gained a `Step` impl whose feature gate its crate then needed.
- **`Step` on unvalidated types only** ("`Step`'s successor laws cannot be upheld" with validation holes). Implemented
  first: over a domain that is one interval no step crosses a hole, so only holes and callbacks rule `Step` out.
- **`#[track_caller]`/`#[must_use]` chosen per function.** Integer forwards had neither attribute and float forwards had
  both; one rule derived from what the body can do replaces the inconsistency.

## Consequences

- Removing the four `PartialOrd` methods or switching `Eq` to a derive is a regression, not a cleanup; the assembly
  fixtures catch the former.
- The inline deviations above (text `Debug`, bitflag value `Display`) are inconsistent with the stated policy;
  unresolved.
- A bitflag value's `Display` is not interchangeable with its integer's.
- `#[must_use]` on forwards can raise `unused_must_use` in user code; that is intended.
- A non-generic wrapper's constants work in `match`; a generic wrapper's do not, since its `==` is not derived.
