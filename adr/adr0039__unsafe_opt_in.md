# ADR 0039: Opt-out `unsafe` code, and where UB can arise

- Status: Implemented (`master@23254e2:PLAN_1.md` Phase 8); opt-out since
  2026-11-29
- Date: 2026-11-28
- Related: `master@23254e2:PLAN_1.md` §4.5, §4.6, §5 (L14, L15), §6 (R11), §7
  (Q26-Q28); `master@23254e2:PLAN_9.md` B5; `src/integral.rs`
  (`storage_expression`, `extract`), `src/integral_items.rs` (`_proven`),
  `src/integral_within.rs` (`_within`), AGENTS.md ("generated code calls no
  `unsafe`"); ADR 0003, ADR 0004, ADR 0019, ADR 0020, ADR 0022, ADR 0023, ADR
  0024, ADR 0036, ADR 0038, ADR 0040

## Context

Generated code is safe today, and no typekin path is UB. Some optimizations have
no safe form: a hull wider than enum storage (ADR 0038) allows, removing the
zero test of `NonZero` construction after validation, and signed `/` whose
`MIN / -1` test no storage removes. The user first wanted an off-by-default
setting that emits `unsafe` where it gives faster code (L14), and the places
where UB can arise documented, today and with it (L15). On 2026-11-29 the
setting became on by default (amendment below); "the opt-in" below means
`unsafe_code = allow`, now the default.

## Decision

- **A wrapper-wide key** (spelling: Q26), `unsafe_code = allow | deny`. Since
  2026-11-29 `allow` is the default (opt-out); see the amendment below. With it,
  typekin emits `unsafe` wherever it buys an optimization no safe form gives.

- **Every use rests on an invariant that holds in every build (R11):** a
  validation that has run, or a proof with formal evidence (ADR 0003, Q10).
  Hence:
  - `lax` with the opt-in is an error (ADR 0036);
  - a domain-aware friend's value outside its domain (possible only through user
    `unsafe`, ADR 0040 L19) becomes UB in the target;
  - the forms resting on proofs wait for the evidence table;
  - below `panic_at = anything` nothing is proven, so only U1, U2 and U5 apply.

- **Forms:**

  | Form                                                                                                                      | Where                                                              | Replaces                                                                                    |
  |---------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------|---------------------------------------------------------------------------------------------|
  | U1 `assert_unchecked(fact)` on every `raw()`/`get_raw` read; pure facts only: the hull, single excluded values, `mul(2^k)` | every validated integer wrapper                                    | enum storage's role for LLVM (ADR 0038), at any hull size; enum storage remains only for niches |
  | U2 `NonZero::new_unchecked`                                                                                               | construction after validation, or of a proven result               | the safe constructor's zero test (`storage_expression`)                                     |
  | U3 `unchecked_add`/`sub`/`mul`/`shl`/`shr`                                                                                | operations proven free of overflow, shift amounts proven < BITS    | `wrapping_*`; adds no-wrap facts                                                            |
  | U4 `assert_unchecked` before signed `/` and `%`                                                                           | divisor proven ≠ 0 and `(MIN, -1)` proven impossible               | rustc's class-A tests, which no safe form removes                                           |
  | U5 `transmute` from the raw value                                                                                         | enum storage construction after validation                         | the `match`                                                                                 |
  | U6 pattern-type storage                                                                                                   | an explicit nightly opt-in (the crate's `nightly` Cargo feature it was planned behind is gone, ADR 0015); an incomplete internal rustc feature | enum storage, at any hull size                                                              |
  | U7 a pointer cast from `&NonZero<T>` to `&T`                                                                              | `AsRef<raw>` on `NonZero` storage, inside `Wrapping` or not        | the missing borrow: `deny` rejects `AsRef<raw>` there                                       |

- **U1 assumes only pure, cheap facts, never callbacks**: an assumed expression
  may not be removed when it contains a call (probe: LLVM ignores `x % 3 != 0`).

- **Debug builds still check.** The `debug_assert!` in `_proven` and `_within`
  stays, and each U form gets a `debug_assert!` of its fact.

- **Where UB can arise (L15):**

  | Source of an invalid value                                                                                                   | Today                                                                                                                                                                       | With the opt-in                                        |
  |------------------------------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------|
  | Wrong closure, precheck or `Within` proof (an analyzer bug)                                                                  | debug builds: the `debug_assert!` panics. Release: the invalid value is stored silently; zero into `NonZero` storage panics ("`{Type}`: zero cannot be stored")              | UB in release; debug builds still panic first          |
  | A friend's value outside its declared domain (possible only through user `unsafe`), taken through a domain-aware friendship | trusted (L19): the target may store an invalid value; zero into `NonZero` storage still panics                                                                              | UB, at construction (U2, U5) or at the first read (U1) |
  | `lax` in release (ADR 0036)                                                                                                  | the invalid value is stored; zero into `NonZero` storage panics                                                                                                             | not allowed: `lax` with the opt-in is an error (R11)   |
  | User `unsafe` (`transmute`, FFI, `bytemuck`) of an invalid raw                                                               | primitive storage: an invalid but defined value. `NonZero` storage: zero is already UB (Rust's validity invariant). Enum storage (ADR 0038): any value outside the hull is UB | UB for any invalid value, at the first read (U1)       |

  Zero in `NonZero` storage is UB today only through user `unsafe`; every
  typekin path panics instead (`storage_expression` uses `NonZeroX::new`). ADR
  0003's earlier claim that a wrong proof "reaches `new_unchecked`" was stale
  (`master@23254e2:PLAN_9.md` B5, corrected 2026-11-28).

- **ADR 0003's objections** to `assert_unchecked` (`unsafe` on every access,
  possible pessimization, correctness invisible to tests) are answered: the
  assembly tests compare it against the safe output (ADR 0019); Miri runs over
  it as its own feature-gated module set (ADR 0020); `deny` restores the safe
  output.

## Answered questions (2026-11-28)

- **Q26. Spelling:** a root key `unsafe_code = allow | deny`; it mirrors rustc's
  `unsafe_code` lint and stays out of profiles. Its default was `deny` until the
  amendment below.
- **Q27. Forms:** U1-U5 for integers; U6 later; floats reject the key with a
  targeted diagnostic; `packed` accepts it as a no-op. Each U form gets a
  `debug_assert!` of its fact, and `lax` with the opt-in is an error (R11).
- **Q28. `#![forbid(unsafe_code)]` in the consumer:** left as is; the opt-in key
  is the record. Generated `unsafe` keeps typekin's spans. Planned as a
  compile-fail test; rustc does not lint macro-generated `unsafe`, so the
  rejection cannot exist (amendment below).

## Rejected alternatives

- **`unsafe` by default** was rejected on 2026-11-28 and adopted on 2026-11-29
  (amendment below).
- **`unsafe` under `lax`.** `lax`'s validation runs only in debug builds, so the
  invariant does not hold in release (R11).
- **Assuming callback results.** An assumed call may stay in the code.

## Consequences

- AGENTS.md's "generated code calls no `unsafe`" now says generated `unsafe` is
  opt-out and `unsafe_code = deny` restores fully safe output.
- ADR 0024's DW3 ("a proof bug cannot become UB") holds only under
  `unsafe_code = deny`.
- `unsafe` core methods are still never forwarded as API (ADR 0022), even where
  typekin uses them internally.
- [INFERENCE] std's own precondition checks on `assert_unchecked`,
  `new_unchecked` and `unchecked_*` also fire when debug assertions are on.

## Amendment 2026-11-29: opt-out

- **The user's decision.** Enum storage's safe `match` compiles to a table (ADR
  0038 amendment); the user chose `unsafe` code as opt-out, so that enum storage
  is on by default and built with `transmute`. Every rule that called `unsafe`
  opt-in now says opt-out.
- **Defaults.** `WrapperWide::unsafe_code()`: as written, else `allow`, except
  `deny` under `enforcement = lax` (R11: explicit `allow` beside `lax` is an
  error) and for floats (the key on a float is an error). Facets, text and
  bitflag's nested `integral = [..]` reject the key; the bitflag root forwards
  it; `packed` accepts it and leaves its output unchanged.
- **Forms implemented.** U1 (`StoragePlan::extract`: the hull assumed on every
  read of a private field, `debug_assert!` first), U2 (`new_unchecked` with a
  debug-build zero test), U3 and U4 (`Maker::unproven`:
  `unchecked_add`/`sub`/`mul`, `assert_unchecked` before a proven `/` or `%`,
  `debug_assert!` first), U5 (enum storage's range test and `transmute`). U6
  waits. `Cfg::generates_unsafe` decides.
- **Q28 finding.** rustc does not lint `unsafe` blocks that an external proc
  macro generates: a consumer with `#![forbid(unsafe_code)]` compiles under the
  default (`FORBIDDEN_UNSAFE_CONSUMER`, a compile-pass case), so the planned
  rejection cannot exist.
- **Tests.** Unit diagnostics (`t_integral`, `t_float`, `t_text`, `t_bitflag`,
  `t_packed`), U3/U4 tokens (`t_proof`), the `STORAGE` assembly case (U1, U5 and
  enum storage against hand-written code; `deny` controls keep their checks),
  and Miri (`src/e2e/test_miri.rs`: the forms on valid values in a release
  build, and a transmuted value outside the assumed hull reported as undefined
  behavior). The whole e2e suite runs under the default `allow`; transmuting
  tests pin `unsafe_code = deny`.
- **Consequence.** UB through a wrong proof, a domain-aware friend's
  out-of-domain value, or user `unsafe` (the table above, "with the opt-in"
  column) is now the default; `unsafe_code = deny` restores the safe column.

## Amendment 2026-11-29: U7, and `NonZero` storage under `deny`

- **U7, the user's decision.** `AsRef<raw>` on `NonZero` storage (and
  `Wrapping<NonZero>`) was rejected because the borrow needs `unsafe`. Under
  `allow` it now exists: `StoragePlan::extract_ref` borrows the `NonZero` (out
  of `Wrapping` by field access) and casts the reference to `&T`, sound because
  `NonZero<T>` and `Wrapping<T>` are `#[repr(transparent)]` with documented
  same-layout guarantees and every `NonZero<T>` value is a valid `T`; a
  `debug_assert!` compares the borrow with `get()`. U6 stays reserved for
  pattern-type storage. Under `deny`, `AsRef` stays off by default there and an
  explicit `with = as_ref_` is an error naming `unsafe_code = allow`
  (`Cfg::settle_as_ref`). Enum and narrow storage hold no raw value and keep
  rejecting it.
- **When U7 goes.** `impl From<&NonZero<T>> for &T` (`more_from_nonzero`) is
  stable in 1.101 (`since = "1.101.0"` in nightly 1.102's `core`). Once
  `rust-version` (1.97) reaches 1.101, the borrow becomes that conversion, U7 is
  retired, and `deny` gets `AsRef<raw>` too. The emitter says so beside the
  cast, and the generated `as_ref` carries the same note as a doc line.
- **Under `deny`, zero joins validation's rejection.** Validated construction
  (`Check::Validate`, `Maker::construction_by`) builds `NonZero` storage through
  `NonZeroX::new` inside the validated branch, and its `None` takes the same
  invalid branch as a rejected value (`Validation::construct_stored`):
  `try_make` returns `Err`, `_or_panic` panics with the validation's message.
  LLVM merges the two tests, so the zero test disappears even where it cannot
  see that validation excludes zero (`mul(3)`: `Code64` in the `DOMAIN_INT`
  assembly case now matches hand-written code without `NonZero` at opt-levels 1,
  2, 3 and s). Constructors without a check in every build (`_proven`,
  `_within`, `lax`'s guarded checks, built results) keep the panicking
  `NonZeroX::new` ("zero cannot be stored").
- **`#[track_caller]` follows.** A constructor that returns a rejected value as
  `Err` (`try_make`, `try_map`, `_or_err`, a friend's `Make::try_make`, a
  `typekin` friend's own) cannot panic once the storage refuses into that `Err`
  (`Maker::rejecting_write_panics`), so it no longer carries `#[track_caller]`
  (`zz_lib::FnAttrs`). Enum storage refuses the same way (ADR 0038).

## Amendment 2026-11-29: U6, pattern-type storage

- **Flag.** `with = pattern_storage` (`IntegralFlag::PatternStorage`, off by
  default; `Cfg::settle_pattern_storage`, `Base::Pattern`). The field is
  `::core::pat::pattern_type!(raw is lo..=hi)` over the domain's hull, which
  must be the same at every pointer width and narrower than the raw type, as for
  enum storage, but at any size. Only `#![feature(pattern_types)]` is needed in
  the crate that declares the type (rustc 1.102.0-nightly 2026-11-28;
  `pattern_type_macro` no longer exists); typekin cannot enable it, so the
  documentation names it.
- **The form.** Writes `transmute` the raw value into the pattern type after
  validation or a proof, with a debug-build test of the hull that panics with
  `Failure::Unstorable` (as U2 tests zero); reads `transmute` back, which is
  always sound. Both are valid in `const fn`. There is no `refusable` write:
  validated construction validates, then stores. LLVM learns the range from the
  type at every load and parameter, so reads assume nothing (no U1).
- **Requirements.** `unsafe_code = allow` (an error naming it otherwise, and
  naming `enforcement = lax` where lax is why), a private field, generated field
  access, no `Wrapping` storage, no `AsRef<raw>`. An explicit
  `with = pattern_storage` turns default enum storage off and is an error beside
  an explicit `enum_storage`, `narrow_storage` or `niche_storage`. It subsumes
  `NonZero` storage as enum storage does. Bitflag value types reject it: their
  value type derives `Clone` and `PartialEq`.
- **What a pattern type lacks** (rustc 1.102.0-nightly 2026-11-28): no
  `PartialEq`, `Eq`, `Hash` or `Debug`, and `<pattern type as Clone>::clone` is
  an internal compiler error at monomorphization ("failed to resolve instance"),
  so a field-wise derived `Clone` breaks the build. Typekin therefore writes
  `Copy` and `Clone` by hand on pattern storage (`Cfg::derives_copy_clone`, the
  path generic wrappers take) and compares through the wrapper's own `Rel`
  friend impls rather than a derived `PartialEq` (`Cfg::structural_eq`):
  constants of such a type do not match as patterns.
- **Assembly** (`STORAGE` case, `STORAGE_PATTERN_OPERATIONS`): an index without
  a bounds check, a divisor without a zero test and a validation that folds,
  each against hand-written code that states the hull with `assert_unchecked`
  (U1): identical at opt-levels 2, 3, s and z, and shorter at opt-level 1, where
  LLVM keeps the bounds check and the zero test the assumption should remove,
  while the parameter's range removes them.
- **Tests.** `src/e2e/test_pattern_storage.rs` (layout, `Option<Option<W>>`,
  round trips at the hull's edges, a hole, a generic wrapper, a constant,
  operators, `Clone`, equality, ordering, `Hash`), diagnostics in `t_integral`
  and `t_bitflag`, Miri (`MIRI_PATTERN_STORAGE`, every `i8` value).

## Sources

- `master@23254e2:PLAN_1.md` §4.5 probe (stable 1.99.1 and nightly 1.102,
  x86-64, opt-level 2; throwaway, deleted); the user's answers of 2026-11-08
  (L14, L15) and 2026-11-28 (R11)
- `master@23254e2:PLAN_9.md` §1 (B5)
