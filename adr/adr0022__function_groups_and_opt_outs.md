# ADR 0022: Function groups and opt-outs

- Status: Accepted (implemented); the 2026-12-17 revisions (the `external` flag on by default; integral and float `Copy` and
  `Clone` always typekin's): Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-12; 2026-12-17: the `external` flag on by default, ADR 0041; overlays' settings instead of
  preset flags; the integral and float `copy` and `clone` flags removed, ADR 0019)
- Related: `typekin-macros/src/zmachinery/zz_flags.rs` (`Flag`, `Flag::of`, `FlagRow`, `FlagSettings::parse`),
  `typekin-macros/src/zmachinery/zz_lib.rs` (`Form`, `check_attributes`, `ItemAttr`, `take_derive`, `derive_attr`,
  `repr_transparent`), `typekin-macros/src/integral/flags.rs` (`IntegralFlag::ROWS`, `INT_ONLY_FLAGS`,
  `FALLIBLE_CONVERSIONS`, `NOMINAL_OFF`), `typekin-macros/src/integral/maker.rs` (`ITEM_ATTRS`),
  `typekin-macros/src/integral/forward.rs` (`make_forwards`), `typekin-macros/src/integral/impls.rs`
  (`operator_checked_forms`, `make_cast_impls`), `typekin-macros/src/integral/items.rs` (`makes_raw`),
  `typekin-macros/src/integral/friend.rs` (`protocol_trait_used`), `typekin-macros/src/integral/cfg.rs`
  (`Cfg::deny_flags`, `Cfg::check_denied`), `typekin-macros/src/text/maker.rs` (`make_forwards`, `ITEM_ATTRS`),
  `typekin-macros/src/bitflag.rs` (`ITEM_ATTRS`), `typekin-macros/src/zmachinery/zz_forward.rs` (the `CORE_*` tables,
  `FLOAT_MATH`); ADR 0001, ADR 0004, ADR 0005, ADR 0013, ADR 0014, ADR 0018, ADR 0019, ADR 0021, ADR 0024, ADR 0026, ADR
  0028, ADR 0030, ADR 0031, ADR 0034, ADR 0038, ADR 0041

## Context

Callers need to leave parts of the generated API out: a derive they implement by hand, a group of `core` forwards whose
methods they want to write themselves, a conversion trait. Every opt-out has to stay sound, so turning something off
cannot break code typekin itself generates. And each opt-out is configuration surface: it has to be parsed, layered
through overlays, checked against what the configuration generates, and kept consistent with the facet crate (ADR 0038).
Which items exist at all is already the overlays' to say (ADR 0014); a flag beside them is only worth having where it
expresses something an overlay does not.

## Decision

### One macro per family, generating by default

- Each family has one macro (`integral` and its fixed-overlay entry points, `float`, `bitflag`, `text`, `packed`; ADR
  0001). It generates the usual derives by default, each a trait flag in the family's `FlagRow` table that `without`
  turns off (the list and what each impl does: ADR 0019). A trait flag holds the trait's inherent functions: `into` is
  `From<Self> for P` and every `into_*`, `try_into` is `TryFrom<Self> for P` and every `try_into_*` (ADR 0018).

- **The `external` flag is on by default** (revised 2026-12-17; ADR 0041). Like the derives, it is a flag `without` turns off:
  `without = external` selects the self-sufficient expansion, and `with = external` states the default. It moves groups, never
  removes them: a group the facet crate provides keeps its flag, and a facet trait brings all its methods (ADR 0038).
  Before the revision `facet` was off by default and `with = external` opted in.

- **Single items have no switch.** `of`, `try_of`, `make`, `try_make`, `_or_panic`, `raw` and the layout assertions
  exist wherever the type has them (ADR 0018); no flag names one. A caller trims the API by overlay (`nominal`, `limit`,
  `counter`, …) or by trait and group flag, not item by item.

- **Every wrapper is `#[repr(transparent)]`.** The generated code makes no layout assumption (safe construction and
  field access only), so transparency is a layout and FFI contract, and it is the same contract on every typekin type.

- **The item writes a derive only where typekin's flag is off.** `zz_lib::check_attributes` (after `take_derive`) admits
  a caller's `#[derive(Std)]` only where the family's `ITEM_ATTRS` row names the flag of typekin's own and that flag is
  off. An item's own `#[repr]` is an error: typekin writes it. Besides doc comments and lint attributes, any other
  attribute on the item, another macro's included, is an error: it could reshape the type or build it without
  validation.

  ``` rust
  #[typekin::integral(without = debug)]
  #[derive(Debug)] // accepted: typekin generates no `Debug`
  pub struct Port(u16);
  ```

  ``` text
  error: typekin generates `Debug`; `without = debug` lets the item derive it
  error: typekin writes the item's `#[repr]`
  ```

  A bitflag enum's `#[repr]` comes from the required `repr = Type`, which sets its bit width and cannot be guessed, and
  its comparisons are always typekin's. An item's own `#[derive(Default)]` is consumed and generated as typekin's
  `Default` (ADR 0018, ADR 0030).

### `core` forwards come in groups

- Every generated function that calls the primitive function of its own name is a row of `CORE_BITS`, `CORE_BYTES`,
  `CORE_MATH`, `CORE_WRAPPING`, `CORE_SATURATING`, `CORE_OVERFLOWING`, `CORE_STRICT`, `CORE_FLOAT`, `FLOAT_MATH`, or
  `CORE_ASCII`, and each table is one group with one flag: `core_bits`, `core_bytes`, `core_math`, `core_wrapping`,
  `core_saturating`, `core_overflowing`, `core_strict`, `core_float`, `float_math`, `core_ascii` (which integer rows go
  where, and which are on by default, is ADR 0018). A caller who wants their own `count_ones` writes
  `without = core_bits` and defines the methods they keep. Constants (`BITS`) stay with their group's flag.

- An operator's `checked_*` form follows its operator, which the overlay decides, and `checked_all` (ADR 0021); a
  forward's `checked_*` form follows its group.

- Text generates the `String`/`str` methods its owner has (`TextOwner`, ADR 0031), and none under `external` (ADR 0038),
  without a flag of their own.

- `with`/`without` take only a family's user flags (`FlagSettings::parse`, `Flag::of`). Any other name is "unknown flag"
  at the name, a `fn_*` name included:

  ``` rust
  #[typekin::integral(without = fn_count_ones)] // error: unknown flag
  pub struct Count(u32);
  ```

- **Overlays alone decide operators and item groups.** The operators (`math_add` … `math_xor`, `math_not`, `math_neg`),
  `map`, the counter API (`first`, `fn_next`, `fn_saturating_next`, `fn_checked_next`) and the clamping constructors
  (`fn_make_clamped`, `fn_from_f64_clamped`) are settings only overlays have a say about: `Flag::of` never returns them,
  so `with`/`without` report them as unknown flags. Their names stay in the rows for `Debug` output. What each overlay
  sets, and how a later overlay with a say overrides an earlier one, is ADR 0014.

- **Generated code never calls a public function a flag can remove.** `Deref`, `AsRef`, `Debug`, `Hash`, `Eq`/`Ord`,
  `FromStr`, Serde, the operators and the facet impls read the raw value or the field (the facet crate's bodies are
  written from the storage, ADR 0038), so turning any group off still compiles. The one forward a trait impl makes is to
  the inherent functions its own flag holds (`From::from` to `into_*`).

### No friend flags

- `without = friend` is an "unknown flag", and no flag configures the friend protocol: the primitive's built-in
  capabilities are the overlays' (`OverlaySpec::primitive`, ADR 0014), a declared friend only adds, and a capability
  trait is declared exactly where something uses it (`protocol_trait_used`; ADR 0024). A type with fewer friends takes a
  overlay that grants its primitive less and declares none. `make` exists only on an unvalidated wrapper, whose
  primitive is a `Make` friend (`makes_raw`, ADR 0018).
- **A friend grants something.** A friend declared without capabilities (`-> []`) would generate nothing, so it is an
  error at the friend in every family but standalone `friends` (`CapabilityPolicy::empty`), and so is a friend declared
  twice, at the second declaration (`duplicated friend`).

### Opt-outs never hide mistakes

- A flag that is unknown, duplicated, or given in both `with` and `without` is an error at the flag (`duplicated flags`,
  `` flag specified in both `with` and `without` ``).
- An explicit `with` of something the type cannot have is an error at the flag (`core_bits requires an integer type` on
  a float; the owner-dependent text flags; ADR 0004, ADR 0031).
- **Settlement never drops an explicit `with` silently.** Settlement turns off a flag that `with` can name only through
  `Cfg::deny_flags`, which records why when a `with` asks for it; one pass, `Cfg::check_denied`, after resolution, after
  settlement for the declaration, and before emission, reports it at the flag
  (`bit_access splits an unsigned value into parts; i16 is signed`). A trait whose required trait is off
  (`IntegralFlag::REQUIRES`: `eq` needs `partial_eq`, `ord` needs `partial_ord` and `eq`) drops where only its default
  turned it on, and is an error where a `with` asks for it. An explicit `without` of something that is off anyway stays
  accepted.

## Evidence

Measured 2026-12-13 with `xscript/phase8_bench/bench.py --runs 5` (the harness of FIX_UB §2.1): per shape, a library
crate of 100 `u32` declarations; dependencies built, then five rounds that `touch` `lib.rs` and time
`cargo +nightly check` (dev profile, proc macro unoptimized) on every crate in turn; the least and median of the five
rounds, and the lines and bytes of every `#[typekin::*]` expansion from `-Zmacro-stats`. rustc 1.102.0-nightly
(fb83c26bd 2026-12-12), x86_64-unknown-linux-gnu. The trees are `cf7f0a0` (before the cuts of 2026-12-12), `0720b2a`
(the cuts, committed together with the standard traits and the performance work of the same plan), and the working tree
of 2026-12-13 on `0720b2a` ("current"). A second run of the script agreed to within 0.2 s on every row, with the same
expansion sizes.

**The four opt-in groups.** On one tree, the default against `with = core_<group>`, which turns the cut back on and so
measures exactly it (`cargo check` least / median in seconds, expansion in bytes):

+----------------------------------+-------------+------------+-------------+------------+
| 100 `u32` declarations           | `0720b2a` s | bytes      | current s   | bytes      |
+==================================+============:+===========:+============:+===========:+
| `integral`                       | 1.70 / 1.76 | 8,634,850  | 2.63 / 2.69 | 8,399,630  |
+----------------------------------+-------------+------------+-------------+------------+
| `integral(with = core_wrapping)` | 1.83 / 1.88 | 9,267,850  | 2.83 / 2.84 | 9,024,630  |
+----------------------------------+-------------+------------+-------------+------------+
| `with = core_saturating`         | 1.77 / 1.79 | 8,851,750  | 2.74 / 2.75 | 8,613,530  |
+----------------------------------+-------------+------------+-------------+------------+
| `with = core_overflowing`        | 1.82 / 1.85 | 9,097,850  | 2.82 / 2.86 | 8,847,430  |
+----------------------------------+-------------+------------+-------------+------------+
| `with = core_strict`             | 1.77 / 1.82 | 8,948,650  | 2.76 / 2.79 | 8,709,430  |
+----------------------------------+-------------+------------+-------------+------------+
| all four                         | 2.01 / 2.05 | 10,261,550 | 3.11 / 3.12 | 9,996,130  |
+----------------------------------+-------------+------------+-------------+------------+
| `integral(domain = 1..=N)`       | 2.17 / 2.28 | 11,086,917 | 3.29 / 3.37 | 10,769,905 |
+----------------------------------+-------------+------------+-------------+------------+
| the same with all four           | 2.59 / 2.65 | 13,592,311 | 3.98 / 4.01 | 13,236,699 |
+----------------------------------+-------------+------------+-------------+------------+

Leaving the four groups off saves 15% of the check (0.31 s of 2.01 s; current 0.48 s of 3.11 s) and 16% of the expansion
on an unvalidated `u32`, and 16–17% of the check (0.42 s; current 0.69 s) and 18% of the expansion on a validated one.
`core_wrapping` is the largest group (7.3% of the default's expansion), `core_saturating` the smallest (2.5%).

**The rest of the commit, `lo{N}`/`hi{N}` among it.** No flag restores the aliases. `cf7f0a0`'s default `u32` (2.03 /
2.07 s, 10,540,570 bytes) against `0720b2a`'s with the four groups back on (2.01 / 2.05 s, 10,261,550 bytes): 0.02 s,
within noise, and 2.6% of the expansion. That residual holds, beside the aliases, this phase's bit-access `impl` emitted
only when non-empty and the removed `Gate::NightlyKonst`, the standard-trait work (`From`/`TryFrom` for the primitive in
place of `Into`/`TryInto`, `u32` shift amounts, `MIN`/`MAX` on unvalidated wrappers), and the performance work (provided
`Make` methods, fewer blanket `{Op}Rhs` impls, the macro's memoized forms). The aliases alone (`lo16`, `hi16`) are 378
of the 101,235 bytes of one `u32` declaration expanded at `cf7f0a0` (`bench.py --expand --shape int`,
`-Zunpretty=expanded`), 0.4%: no measurable compile-time effect. The validated shape agrees: `cf7f0a0` 2.61 / 2.70 s and
13,639,059 bytes, `0720b2a` with the four groups 2.59 / 2.65 s and 13,592,311 bytes (0.3%, the shared `__is_valid`
included).

**The current tree's check time.** Current checks each shape 0.6 to 1.1 s per 100 declarations slower than `0720b2a`, at
a smaller expansion. That is typekin's own work: `cargo +nightly rustc --profile check -- -Ztime-passes` on the `int`
crate the script writes gives `macro_expand_crate` 1.51 s against 0.62 s (least of two). Compare current only with
current.

## Rejected alternatives

- **Check-only friends.** A friend declared with a conversion but no capability got a generated check that named its
  callback without calling it (`let _: fn(Source) -> Raw = callback;`, or a `[const] FnOnce(Source) -> Raw` bound where
  the friendship was `const`). Removed: it generated nothing a caller could use, while a friend that grants nothing is a
  mistake in every other family.
- **Per-function removal, `without = fn_<name>`.** Implemented first and removed: every row of the forward tables, its
  `checked_` form, each operator's checked form, and every text method could be removed one by one, a few hundred names
  in all. Each removal had to be keyed by form and name (`Forward`, `Removals`, `FlagGrammar`; `fn_try_push` was the
  `Try` form of `push`), layered through overlay bodies, checked against what the configuration generates ("`fn_floor`
  removes nothing: no generated function `floor`"), refused with `with` (opt-out only), and refused under `external`, where a
  facet trait brings all its methods. The owner's review kept the group flags and dropped the per-function names: a
  group flag gives the same escape (turn the group off, write what you keep), which the facet crate already imposed, and the
  three diagnostics had nothing left to check.
- **Switches for single items**: `fn_make`, `fn_try_make`, `fn_or_panic`, `fn_conv_of`, `fn_conv_into`,
  `fn_conv_try_into_lossless`, `fn_conv_try_into_lossy`, `assertions`, and a `repr` flag in every family that let the
  item write its own `#[repr]`. Implemented first and removed: checked on a plain `struct W(u32)`,
  `without = fn_conv_into` and `without = fn_conv_try_into_lossy` broke typekin's own `Into` and `TryInto` impls unless
  written beside `without = into` or `without = try_into`; `without = fn_or_panic` failed under hiding (ADR 0013) and
  otherwise asked the user to write `_or_panic` by hand, giving up `NonZero` storage, closure proofs, enum storage and
  `prove` (ADR 0005); `without = fn_try_make` turned off the literal macro (ADR 0034) and the `Within` table check (ADR
  0026), and `packed` had to force it on. The owner's review: individual items are not configurable; overlays and trait
  flags decide what is generated. Custom validation is a `valid` callback.
- **Keeping `fn_make` and `fn_conv_of` for trimming the API.** An overlay already owns the API's shape, and one flag per
  item is the per-function surface above under other names.
- **User flags for operators and item groups** (`math_add` … `math_xor`, `math_not`, `math_neg`, `first`, `fn_next`,
  `fn_saturating_next`, `fn_checked_next`, `fn_make_clamped`, `fn_from_f64_clamped`, and `map`). Implemented first: the
  overlays used them as presets, and each needed denials that guarded an explicit `with` (`saturating`'s `%` and bitwise
  operators, a circular counter or clamping constructor, unsigned `Neg`). The owner's decision: an overlay may turn
  these on or off as it wishes, and the configuration surface exposes nothing about them; the clamping constructors
  exist wherever the domain allows (ADR 0027).
- **Group flags `arith`, `bitwise` and `neg`, or one `next` flag for the counter API.** They would let a caller restore
  operators or items an overlay removed; overlays are the only source.
- **Flags for the friend protocol** (`self_friend_make`, `self_friend_math_ops`, `self_friend_math_bit`,
  `self_friend_rel`, `friend_seal`, `friendzone_seal`, the `friendzone_friend_*` flags, `within_source`). A protocol
  part could be turned off only where nothing used it, so those flags could only remove what was unused anyway (ADR
  0024).
- **Dropping `as_ref` with the single-item switches.** It is a trait impl like `Debug` and `Hash`, which keep their
  opt-outs.
- **Group flags for text methods** (`text_reads`, `text_edits`). Nothing asked for them. A text's reads and its
  validated edits cannot break the invariant (ADR 0031), so there is nothing to protect by removing one; a group flag
  can be added as a `FlagRow` when a use appears.
- **Per-function removal for checked forms only.** `checked_all` and the operators already decide them.
- **Letting rustc fail when an opted-out function is still used.** The original plan: "We don't care if some other code
  uses it, since rustc will just fail compilation". It was made impossible instead, because a missing public function
  does not always fail: with `as_str` removed, text's `Deref` resolved to the unstable `str::as_str`, and "with that
  feature enabled it would recurse forever". Generated code therefore reads the field.
- **Fixing `without = friend`.** The flag only skipped the friend trait impls, but comparisons and `make`/`of` go
  through those traits, so every use failed to compile (missing `PartialEq`/`PartialOrd`, "`u16: Make` is not
  satisfied"). "No program using it could have compiled", so removing it broke nobody.
- **Separate full and manual macros** (`ty_integral`, `ty_bitflag`, `ty_text` beside manual versions, injecting `repr`
  and derives). Flags compose with overlays, `konst` and hiding, keep the macro list small, and avoid duplicate
  expansion paths; an all-or-nothing entry point does not. Plain derives also impose bounds on generics, so generic
  integrals get hand-written `Copy`/`Clone` (ADR 0019), and a bitflag enum's `repr` still had to come from the caller.
- **Requiring a caller-written `#[repr(transparent)]`.** It enforced a property the macros do not need and rejected
  valid wrappers.
- **`copy` and `clone` as opt-out flags on integral and float, so a caller can supply or drop each one** (the item
  deriving them beside `without = [clone, copy]`; superseded 2026-12-17). Generated code needs `Copy` (it reads
  `Self::raw(*self)`, a `Rel` friend's `Copy` is asserted, a packed values struct derives it), so turning it off broke
  code typekin generates, and with the item in the hidden module there is no supported way to supply it. Both are always
  typekin's (ADR 0019), as on bitflag and packed.
- **Never generating `#[repr(transparent)]`.** It breaks the default layout contract.
- **Parsing and reconciling a caller `repr` beside typekin's.** Extra policy, conflicts and edge cases; typekin writes
  the `repr`.

## Consequences

- Opting out of one forward means opting out of its group and writing the rest by hand; a new group, text's included, is
  a new `FlagRow`.
- Every new forward is a row of one of the group tables, and generated impls must not call public forwards.
- `without` of a flag the type does not have is accepted silently (`without = core_bits` on a float); only the explicit
  `with` is an error.
- An unused friend callback must still have the type the protocol expects.
- A caller derive beside typekin's own is an error that names the flag to turn off, never a silent duplicate; a caller
  `#[repr]` is always an error.
- An operator set is chosen by overlay: `overlay = [circular, point]` leaves out `+` (`examples/my_tcp.rs`), and a
  circular type with bitwise operators is not expressible.
