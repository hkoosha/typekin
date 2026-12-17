# ADR 0019: Generated trait impls and function attributes

- Status: Accepted (implemented); the 2026-12-17 revision (integral and float always `Copy` and `Clone`, `PartialOrd`
  needing `PartialEq`): Accepted (not yet implemented)
- Date: 2026-11-04 (revised 2026-12-15; 2026-12-17: the `copy` and `clone` flags removed)
- Related: `typekin-macros/src/integral/impls.rs` (`make_partial_ord`, `partial_ord_forms`, `partial_ord_body`,
  `explicit_float_order`, `make_eq`, `make_ord`, `make_debug`, `make_as_ref`, `Maker::plan_step`, `make_range`,
  `step_direction`), `typekin-macros/src/integral/cfg.rs` (`Cfg::structural_eq`, `structural_ord`, `derived_comparison`,
  `derives_copy_clone`, `Cfg::settle_step`), `typekin-macros/src/integral/compute.rs` (`step_or_panic`),
  `typekin-macros/src/zmachinery/zz_lib.rs` (`FnAttrs`, `repr_transparent`, `check_attributes`),
  `typekin-macros/src/text/maker.rs`, `typekin-macros/src/bitflag.rs` (`flag_format_body`),
  `typekin-macros/src/ztests/e2e/test_integral.rs` (`structural_eq`, the `step_*` tests),
  `typekin-macros/src/ztests/e2e/test_partial_ord_asm.rs`; ADR 0004, ADR 0008, ADR 0009, ADR 0010, ADR 0012, ADR 0014,
  ADR 0016, ADR 0020, ADR 0022, ADR 0024, ADR 0028, ADR 0038, ADR 0040

## Context

Every wrapper gets a fixed set of standard trait impls for comparing, hashing, formatting and stepping it with itself.
Each must cost nothing over the raw type, work under `konst` and with generics, and print usefully. Several of these
choices look like simplifiable boilerplate; this records why they are not. The impls against other right-hand types
(operators, and comparisons with `Rel` friends) are ADR 0020; float `Eq`/`Ord`/`Hash` totality is ADR 0004.

## Decision

### Comparison and hashing

- **Same-type comparisons are core's derives** wherever typekin can derive them (`Cfg::derived_comparison`), each
  `derive_const` where the trait is const, so they get core's `const` support and the compiler's own handling of derived
  comparisons:
  - `PartialEq`, and on integers `Eq`, where `==` is structural (`Cfg::structural_eq`): a non-generic wrapper typekin
    declares, whose field has a `PartialEq`;
  - `PartialOrd`, and on integers `Ord`, where ordering is structural as well (`Cfg::structural_ord`): the stored field
    orders as the raw value does. Plain, `NonZero`, and narrow storage do; enum storage does too, since its enum derives
    the same comparisons and its variants are the values in order; niche storage encodes the value, so it does not.
  - Text derives all four on every owner: each compares as its `str`.

  A derived `PartialEq` also lets the type's constants match as patterns: Rust accepts a constant pattern only for a
  type whose `PartialEq` is derived (`StructuralPartialEq`).

  ``` rust
  match status {
      HUB_STATUS_OK => "ok",
      HUB_STATUS_TIMEOUT => "timeout",
      _ => "other",
  }
  ```

  The wrapper is then not its own `Rel` friend, not even when declared (`_(Self) -> Rel`): coherence accepts the derive
  beside the friend impls because the private `Rel` is known not to hold for it (ADR 0024).

- **Where typekin cannot derive them**, they are written by hand: `Eq` as an empty impl, `Ord` through `partial_cmp`. A
  generic wrapper (a derive would bound the parameters), a bitflag value type the user declares, and pattern storage,
  whose field has no `PartialEq` (ADR 0012), compare with themselves as one of their own `Rel` friends; niche storage
  derives `==` and writes its ordering. A float has no derivable `Eq` or `Ord`: a NaN-free float writes both, its `Ord`
  without a panic path (ADR 0004), beside its derived `PartialOrd` (the scope allows
  `clippy::derive_ord_xor_partial_ord`).

- **Written `PartialOrd` methods only where core's defaults cost instructions.** Core's default `lt`/`le`/`gt`/`ge` go
  through `partial_cmp`. For integers LLVM folds them into one comparison on every assembly target and opt-level; for
  floats it does not fold `ge` on AArch64 and ARM at opt-levels 1, s, and z (Evidence). `explicit_float_order` names
  those targets (`any(target_arch = "aarch64", target_arch = "arm")`), and `partial_ord_body` writes `partial_cmp`,
  `lt`, `le`, `gt`, and `ge` out:
  - same type, derived: an integer keeps the derive alone; a float derives under `cfg_attr(not(..))` and writes its impl
    under `cfg(..)` of those targets;
  - under `rt`, the other `PartialOrd` impls (each `Rel` friend, the primitive on the left, a same type that does not
    derive) forward `partial_cmp` to the runtime's `Compare` (ADR 0038) with core's other defaults; a float's are
    written under `cfg(..)` of those targets and forward under `cfg(not(..))`;
  - without `rt` those impls write all five methods on every target.

- **`Hash`** hashes the raw value (a float's per ADR 0004).

### Formatting

- **`Debug` prints the type name**: `Foo(42)`, `Foo("abc")` (`debug_tuple`). User rule: "a `Foo(42)` must not only print
  `42` it must print `Foo(42)`."
- **`Display`** is off by default for integral, float and bitflag (`with = display`), and on by default for text. A
  bitflag enum displays its flag name; a bitflag value displays its set flags' names joined by `|`, then the leftover
  bits in hex (`"Read | Write | 0x8"`, `flag_format_body`), the grammar its `FromStr` parses (ADR 0028).
- `Binary`, `Octal`, `LowerHex` and `UpperHex` (`fmt_binary`, `fmt_octal`, `fmt_hex_lower`, `fmt_hex_upper`) forward to
  the raw value on integers; the exponent formats (`fmt_exp_lower`, `fmt_exp_upper`) are opt-in for integers.

### Defaults and layout

- Each impl is a trait flag (ADR 0022 owns how flags opt out): integral and float have `debug`, `hash`, `partial_eq`,
  `eq`, `partial_ord`, `ord`, and `as_ref` (`AsRef` of the raw value where the storage lends one, ADR 0012) on; text has
  `clone`, `debug` and `hash`, and no `copy` flag; bitflag has `debug` and `hash`, and its enum always derives `Clone`
  and `Copy` (ADR 0028). `PartialOrd` needs `PartialEq`, `Eq` needs `PartialEq`, and `Ord` needs `PartialOrd` and `Eq`:
  one whose required trait is off drops, and is an error where a `with` asks for it (ADR 0022).
- **Integral and float wrappers are always `Copy` and `Clone`, typekin's** (revised 2026-12-17, not yet implemented).
  Generated code reads the value as `Self::raw(*self)` (the formatting impls, comparisons with the primitive, the
  assignment operators, Serde, the runtime's `Compare`), another type asserts the `Copy` of a `Rel` friend (ADR 0024),
  and a packed record's values struct derives `Copy` over its field types (ADR 0029); `Clone` is there as `Copy`'s
  supertrait. The item and its field live in the hidden module (ADR 0013), so no supported shape lets a caller supply
  them instead. `with`/`without = copy` and `clone` are unknown flags there, and an item's own `#[derive(Copy)]` or
  `#[derive(Clone)]` is the generic unsupported-attribute error (ADR 0022). Bitflag (ADR 0028) and packed (ADR 0029)
  already work this way.
- **Every wrapper is `#[repr(transparent)]`**, and no flag turns it off; a bitflag enum's `#[repr]` is the required
  `repr = Type` (ADR 0028). An item's own `#[repr]` is an error ("typekin writes the item's `#[repr]`"; ADR 0022).

### `Step`

- **The `step` overlay** (ADR 0014) emits the unstable `core::iter::Step`, even with `konst = none` (ADR 0010); nothing
  else does. It is a modifier like `checked`: it selects no arithmetic and stands beside any overlay in a list. A
  fixed-overlay macro takes no `overlay`, so a counter that steps is written with `integral`:

  ``` rust
  #[typekin::integral(overlay = [counter, step], with = nightly)]
  pub struct Index(u32);
  ```

- It is an error at its name without `with = nightly` (ADR 0010), beside a circular overlay (wraparound breaks `Step`'s
  successor laws), on a float, and beside `checked` where a step can fail (`Cfg::settle_step`, below); at the first
  callback beside `valid` callbacks; and at the domain where the accepted domain is not one interval at every pointer
  width (`Maker::plan_step`).

- **Over one interval** the raw steps between two valid values are all valid, so `steps_between` forwards to the
  primitive's. `forward_checked` and `backward_checked` take the primitive's checked step through `Maker::compute`
  (`OpRef::Step`) and validate it: `None` past the domain. The `_overflowing` pair takes the primitive's overflowing
  step and, on a validated type, clamps it to the domain's hull with the flag set where it overflowed or left the
  domain: it saturates, which keeps `Step`'s fold invariant.

- **`forward` and `backward` are overridden** too (`OpRef::StepOrPanic`), stepping as the overlay's arithmetic does:
  `int` follows the primitive's `Step` (a panic under `overflow-checks`, a wrap otherwise; ADR 0009), the wrapping
  overlays wrap, `sequential` panics with typekin's `Overflow` message in every build, and `saturating` stops at the
  domain's ends (ADR 0016). A result outside the domain then fails validation as an operator's does. This replaces
  core's default `forward`/`backward`, which always panic.

- `Step` fixes the outputs of `forward` and `backward` to `Self`, so a step that can fail has no form under the
  `checked` overlay (ADR 0008): `step` beside `checked` is an error for checked and primitive arithmetic, and for the
  wrapping overlays on a validated type. A `saturating` step and an unvalidated wrapping step cannot fail.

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

- On 2026-12-15, with `rustc 1.102.0-nightly (995a63205 2026-12-14)`, a wrapper that implements only `partial_cmp`
  (core's default `lt`/`le`/`gt`/`ge`) against the raw comparison, on x86_64, aarch64, armv7, and i686 at opt-levels 1,
  2, 3, s, and z: every integer shape (`u8` to `u128`, signed and unsigned, `NonZero`, a hull assumed by
  `assert_unchecked`) and float `lt`, `le`, and `gt` compile alike; float `ge` costs 3→8 instructions on aarch64 at 1
  and s, 3→6 at z, and 5→11 on armv7 at 1, s, and z. A derived `PartialOrd` (only `partial_cmp`) measures the same, and
  a derived `Ord`'s `cmp` matches the raw `cmp`. The explicit methods are identical to the raw comparison on all four
  assembly targets (ADR 0040). The decision's first measurement (3→8 on aarch64, 8→15 on armv7) did not record the kind.
  `test_partial_ord_asm.rs` (case `partial_ord`) fails once LLVM folds the float `ge` on those targets.
- Marking `Result`-returning functions `#[must_use]` as well, measured on expanded examples, raises
  `clippy::double_must_use`.

## Rejected alternatives

- **Default `PartialOrd` methods through `partial_cmp` for floats on AArch64 and ARM.** Costs instructions at the small
  opt-levels (Evidence).
- **Explicit methods for every kind and target** ("one shape; protects ints from future LLVM changes"). Implemented
  first; the explicit methods kept typekin from core's derives, which bring `derive_const` and the compiler's own
  handling of derived comparisons, and integers no longer need them (Evidence).
- **A hand-written `Eq` everywhere.** Recorded first because a derive could not emit `const impl` and would bound the
  generic parameters; `derive_const` emits the former, and generic wrappers keep the hand-written impl.
- **Same-type comparison only as the wrapper's own `Rel` friend** (one generic `impl<T: Rel> PartialEq<T>` covering
  `Self`). Implemented first and replaced for non-generic wrappers: a downstream crate had to guard `HUB_STATUS_TIMEOUT`
  instead of matching it, since only a derived `PartialEq` makes a constant a pattern.
- **`Debug` printing only the raw value** (text printed `"abc"`). Rejected by the user rule above.
- **Unconditional `Clone` and `Copy`.** Implemented first; they became opt-out flags like `Debug` and `Hash` ("same way
  copy is implemented"), so a caller can supply or drop each one. Reinstated 2026-12-17 for integral and float (see
  below).
- **`copy` and `clone` as opt-out flags, so a caller can supply or drop each one** (superseded 2026-12-17). Generated
  code needs both (`Self::raw(*self)`, `Rel` friends' `Copy`, packed values structs), so turning one off reached rustc
  unless the item derived it back, and with the item in the hidden module there is no supported way to supply them.
- **A `repr` flag** letting the item write its own `#[repr]`. Every wrapper has the same layout contract instead (ADR
  0022).
- **`Display` opt-in for text too.** Text is default-on with an opt-out; no further reason recorded.
- **Bitflag value `Display` exactly as the underlying integer** (padding, `#x`, `b`, `o`, checked on all 12 reprs; a
  user request). Implemented first and reversed to flag names plus hex leftovers; no reason recorded for the reversal.
  `raw()` with integer formatting gives the integer's form.
- **Core's default `Step::forward`/`backward`.** They always panic, whatever the overlay's arithmetic.
- **A `range` trait flag** (`with = range`) for `Step`, beside the other trait flags. Implemented first: its feature
  gate was a second opt-in that rustc, not typekin, reported missing. The nightly-only output is behind one flag (ADR
  0010), and `Step` is asked for by overlay, which fails at expansion where the type cannot step.
- **`with = nightly` alone adds `Step` wherever a type can step.** Tried first: a type that could not step got none
  silently, and every nightly type gained a `Step` impl whose feature gate its crate then needed.
- **`Step` on unvalidated types only** ("`Step`'s successor laws cannot be upheld" with validation holes). Implemented
  first: over a domain that is one interval no step crosses a hole, so only holes and callbacks rule `Step` out.
- **`#[track_caller]`/`#[must_use]` chosen per function.** Integer forwards had neither attribute and float forwards had
  both; one rule derived from what the body can do replaces the inconsistency.

## Consequences

- Writing out the float `PartialOrd` methods on AArch64 and ARM is kept only while `test_partial_ord_asm.rs` passes;
  when it fails, drop them (`explicit_float_order`). Deriving where typekin can is the default; replacing a derive with
  a hand-written impl is a regression, not a cleanup.
- The inline deviations above (text `Debug`, bitflag value `Display`) are inconsistent with the stated policy;
  unresolved.
- A bitflag value's `Display` is not interchangeable with its integer's.
- `#[must_use]` on forwards can raise `unused_must_use` in user code; that is intended.
- A non-generic wrapper's constants work in `match`; a generic wrapper's do not, since its `==` is not derived.
