# ADR 0038: Storage that tells rustc and LLVM the domain

- Status: Implemented (`master@23254e2:PLAN_1.md` Phase 7)
- Date: 2026-11-28
- Related: `master@23254e2:PLAN_1.md` §4.4, §5 (L10, D7), §7 (Q21, Q23);
  `src/integral.rs` (`StoragePlan`, `Base`, `storage_expression`, `extract`),
  `src/integral_cfg.rs` (`requires_non_zero_storage`, `settle_as_ref`),
  `src/zz_domain_closure.rs` (`ResolvedDomain`); ADR 0011, ADR 0013, ADR 0019,
  ADR 0033, ADR 0034, ADR 0039

## Context

Typekin knows the domain; rustc and LLVM do not. Proofs (ADR 0003) remove
typekin's own checks, but not rustc's class-A tests (`/ 0`, `MIN / -1`), which
no safe code removes, nor bounds checks in the user's code. Generated code
should be rewritten wherever a different shape lets rustc and LLVM see the
domain (L10).

## Decision

- **Finding, not a decision (formerly R10).** Without `unsafe`, rustc and LLVM
  learn a domain through two channels: the storage type's validity range
  (`range` on parameters, `!range` on loads, surviving calls and memory), and a
  dominating branch inside one inlined body, lost at the next store or call. So
  typekin's knowledge reaches LLVM through the choice of storage.

- **Probe** (`master@23254e2:PLAN_1.md` §4.4; stable 1.99.1, x86-64, opt-levels
  1 and 2):

  | Storage                                                      | Code                                                    | Result                                      |
  |--------------------------------------------------------------|---------------------------------------------------------|---------------------------------------------|
  | enum `#[repr(u8)]`, discriminants `1..=100`, passed by value | `1 <= raw && raw <= 100`                                | folded to `true`                            |
  | same, loaded from `&[Pct]`                                   | same                                                    | folded; only the slice bounds check remains |
  | same                                                         | `x / raw`                                               | no zero test (`divb` alone)                 |
  | same                                                         | `[u8; 101][raw]` in user code                           | no bounds check                             |
  | same                                                         | safe construction `match raw { 1 => V1, …, _ => None }` | `lea; cmp; cmov`: one range test            |
  | enum `#[repr(i8)]`, `-127..=0`                               | `raw / b` after testing `b != 0`                        | the `MIN / -1` test is gone                 |
  | `NonZeroU32`, `NonZeroI32`                                   | `x / b.get()`                                           | no zero test; signed keeps `MIN / -1`       |
  | plain `u32`                                                  | `a / b`                                                 | zero test and panic call remain             |

  Compile cost per type over plain storage (rustc only): 7 ms at 256 enum
  values, 32-45 ms at 1 024, 172-315 ms at 4 096. One typekin expansion takes
  about 6 ms.

- **Encodings:**

  | Encoding                                                           | LLVM learns             | Cost                                                | Layout                                                  |
  |--------------------------------------------------------------------|-------------------------|-----------------------------------------------------|---------------------------------------------------------|
  | Enum, `#[repr(raw)]`, one variant per value of the hull `[lo, hi]` | the exact hull          | compile time grows with the hull; reads free (`as`) | size, alignment and scalar ABI unchanged; niches appear |
  | `NonZero` (today, D7)                                              | `raw != 0`              | none                                                | unchanged                                               |
  | Niche storage (ADR 0034, opt-in)                                   | `raw != e`              | one encode per write, one decode per read           | unchanged; `Option<W>` keeps W's size                   |
  | Narrower primitive field                                           | the narrow type's range | none                                                | **`size_of` changes**                                   |

- **Rules, if enum storage is adopted (Q21):**
  - one storage type per wrapper, precedence enum (subsuming `NonZero` when the
    hull excludes 0), then `NonZero`, then niche (ADR 0034), then `Wrapping`;
    each a `Base` arm of `StoragePlan`, chosen where `requires_non_zero_storage`
    chooses today;
  - the enum covers every value of the hull, holes included; holes stay
    validation's job. A value outside the hull cannot be stored: that test runs
    on every construction path, domain-aware friends included, folds where a
    friend's domain implies it, and is never guarded under `lax`;
  - the same hull at every pointer width, or no enum storage (ADR 0013);
  - a private field, no `AsRef<raw>` (`settle_as_ref`), `raw()` returns the
    primitive; the enum derives only `Clone` and `Copy`, and traits on the
    wrapper go through `raw()` (deriving more roughly doubled the 4 096 row);
  - safe `match` construction and `as` reads, both valid in `const` (under
    `unsafe_code = deny`; the default `allow` builds it with a range test and
    `transmute`, U5; see the amendment below);
  - bitflag value types need an explicit opt-in in the nested `integral = [..]`
    (ADR 0033 D0.5);
  - `#[repr(u128)]`, `#[repr(i128)]` and `#[repr(usize)]` enums compile on
    stable 1.99.1; to be checked against `rust-version` 1.97.

- **Limits.** LLVM learns one interval plus single excluded values, and nothing
  at opt-level 0. Holes, `mul`, callbacks and closure under an operation stay
  typekin's proofs. No signature depends on what LLVM folds.

## Answered questions (2026-11-28)

- **Q21. Enum storage** is the default when the hull has at most 256 values at
  every width and the domain is not the whole type: `without = enum_storage`
  turns it off, `with = enum_storage` raises the limit to 4 096; every validated
  `u8`/`i8` qualifies. The rules above hold as written; the 2026-11-29 amendment
  ties the default to `unsafe_code = allow`.
- **Q23. Narrower primitive field**: an opt-in flag. It changes `size_of`, so it
  is never chosen by default.

## Amendment 2026-11-29: implementation and the `match` finding

- **The safe `match` construction is not free.** Measured with rustc nightly,
  x86-64, opt-levels 1, 2, 3 and s: where the constructor's input comes from a
  narrower type (`u8 as u32`, a `Within` or `typekin` friend), LLVM compiles
  `match raw { 0 => Some(V0), … }` into a jump table or a lookup-table load
  instead of one range test; a guarded `match`, reversed arms and a constant
  array behave the same. The user's answer: generated `unsafe` becomes opt-out
  (ADR 0039), and enum storage builds its value with a range test and
  `transmute` (U5), which folds.

- **Default.** Enum storage is on by default (Q21: hull of at most 256 values at
  every width, narrower than the raw type) under `unsafe_code = allow`, the new
  default. Under `unsafe_code = deny` it is opt-in (`with = enum_storage`, safe
  `match`); under `enforcement = lax` it is off by default, because release
  builds keep values outside the domain, which the storage cannot hold. An
  explicit `with = as_ref_` keeps the default storage primitive instead of
  failing; beside a domain without zero that is `NonZero` storage, which lends
  `&raw` under `allow` by a pointer cast (ADR 0039, U7) and rejects
  `with = as_ref_` under `deny`.

- **Code.** `Cfg::settle_enum_storage`/`enum_hull` (`src/integral_cfg.rs`)
  decide it; `Base::Enum { lo, hi, name }` (`src/integral.rs`) emits the
  `__{Type}Storage` enum beside the item (`StoragePlan::declaration`, deriving
  `Copy`, `Clone`, `PartialEq`, `Eq` as the wrapper's derives need), writes
  through `__typekin_store` and the `Failure::Unstorable` literal, and reads
  with `as`. Bitflag value types take it only with
  `integral = [with = enum_storage]`.

- **Narrow storage (Q23)** is `with = narrow_storage`
  (`Cfg::settle_narrow_storage`, `Base::Narrow`): the narrowest fixed-width
  primitive of the raw type's signedness holding the hull; an alternative to
  enum storage, rejected on bitflag value types.

- **Tests.** `src/e2e/test_enum_storage.rs`, with one test per construction path
  for a value outside the hull (`outside_the_hull`: validating paths reject it;
  a `Within` source outside its domain stops at the debug-build proof check, and
  the storage write rejects it in every build); unit diagnostics in
  `t_integral`; the `STORAGE` assembly case (`test_storage_asm.rs`): an index
  without a bounds check, a divisor without a zero test, validation folded, each
  against hand-written code, with `unsafe_code = deny` controls that keep their
  checks, and the default never longer than the `deny` output (U1-U5, opt-levels
  1, 2, 3, s and z). The other erasure cases pin `unsafe_code = deny`, as their
  probes are written.

- **Compile time of the implementation** (2026-11-29, rustc 1.102.0-nightly
  2026-11-28, x86-64, 20 `u16` wrappers per crate, best of three clean builds of
  the crate, cost per type over `without = enum_storage`):

  | Hull  | Default (`transmute`), debug / release | `unsafe_code = deny` (`match`), debug / release |
  |-------|----------------------------------------|-------------------------------------------------|
  | 256   | 3 ms / 3 ms                            | 6 ms / 8 ms                                     |
  | 1 024 | 10 ms / 10 ms                          | 24 ms / 24 ms                                   |
  | 4 096 | 39 ms / 39 ms                          | 125 ms / 132 ms                                 |

  The default costs less than the prototype's 7 ms, 32-45 ms and 172-315 ms,
  which built every value with a `match`; the `deny` write's `match` roughly
  triples the default at the 4 096 limit.

- **Out-of-hull writes join validation's rejection** (2026-11-29). As `NonZero`
  storage under `deny` does (ADR 0039), validated construction writes enum
  storage through `__typekin_store` inside the validated branch, and its `None`
  takes validation's invalid branch (`StoragePlan::refusable`,
  `Validation::construct_stored`): `try_make` returns `Err` and loses
  `#[track_caller]`, `_or_panic` panics with the validation's message. Paths
  without a check in every build keep the `Failure::Unstorable` panic. Measured
  with rustc nightly, x86-64, probes for `try_make`, `map`, `+` and `FromStr` on
  `(1..=200) & !mul(3)` (`u8`), `10..=90` (`u32`) and `(1..=200) & !{7, 9}`
  (`i16`): identical at opt-level 3 under the default `allow`; with
  `unsafe_code = deny` and `with = enum_storage` (the `match` constructor) never
  longer, and shorter at opt-level 1 (`try_make` on the `mul(3)` domain: 19 to 9
  instructions) and s. The assembly cases pass unchanged.

- **Precedence with the opt-in storages** (2026-11-29). Niche storage (ADR 0034)
  and pattern-type storage (ADR 0039, U6) are implemented. One storage per
  wrapper: an explicit `narrow_storage`, `pattern_storage` or `niche_storage`
  turns default enum storage off, and two explicit storages of
  `IntegralFlag::STORAGE_FLAGS` are an error ("… are alternatives; choose
  one"). Without one, the precedence stays enum, then `NonZero`, then
  `Wrapping`; niche storage applies only on request and only to a domain that
  admits 0, so it never meets `NonZero` storage, and it rejects `Wrapping`
  storage, as enum, narrow and pattern storage do.

## Rejected alternatives

- **`assert_unchecked` instead of storage, by default.** Needs `unsafe`; it is
  ADR 0039's U1, on by default since 2026-11-29 beside enum storage, not a
  replacement for it.
- **Deriving `Debug`, `Hash`, `Ord` on the enum.** Doubles compile cost; traits
  go through `raw()`.

## Consequences

- User `unsafe` code that transmutes an out-of-hull primitive into an
  enum-stored wrapper (FFI, `bytemuck`, `transmute`) becomes UB; today it is
  only an invalid value. `Option<Wrapper>` can shrink. Both are observable
  layout facts and need documenting.
- Implementation: `master@23254e2:PLAN_1.md` Phase 7, with assembly tests (ADR
  0019) and a `without = enum_storage` negative control.

## Sources

- `master@23254e2:PLAN_1.md` §4.4 (probes and compile costs, throwaway,
  deleted); the user's answers of 2026-11-08 (L10) and 2026-11-28 (R10 became a
  finding)
- ADR 0034 (niche storage measurements)
