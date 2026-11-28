# ADR 0038: Storage that tells rustc and LLVM the domain

- Status: Accepted (not implemented); Q21 and Q23 open
- Date: 2026-11-28
- Related: `PLAN_1.md` §4.4, §5 (L10, D7), §7 (Q21, Q23);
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

- **Probe** (`PLAN_1.md` §4.4; stable 1.99.1, x86-64, opt-levels 1 and 2):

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
  - one storage type per wrapper, precedence enum (subsuming `NonZero` when
    the hull excludes 0), then `NonZero`, then niche (ADR 0034), then
    `Wrapping`; each a `Base` arm of `StoragePlan`, chosen where
    `requires_non_zero_storage` chooses today;
  - the enum covers every value of the hull, holes included; holes stay
    validation's job. A value outside the hull cannot be stored: that test runs
    on every construction path, domain-aware friends included, folds where a
    friend's domain implies it, and is never guarded under `lax`;
  - the same hull at every pointer width, or no enum storage (ADR 0013);
  - a private field, no `AsRef<raw>` (`settle_as_ref`), `raw()` returns the
    primitive; the enum derives only `Clone` and `Copy`, and traits on the
    wrapper go through `raw()` (deriving more roughly doubled the 4 096 row);
  - safe `match` construction and `as` reads, both valid in `const`;
  - bitflag value types need an explicit opt-in in the nested
    `integral = [..]` (ADR 0033 D0.5);
  - `#[repr(u128)]`, `#[repr(i128)]` and `#[repr(usize)]` enums compile on
    stable 1.99.1; to be checked against `rust-version` 1.97.

- **Limits.** LLVM learns one interval plus single excluded values, and nothing
  at opt-level 0. Holes, `mul`, callbacks and closure under an operation stay
  typekin's proofs. No signature depends on what LLVM folds.

## Open questions

- **Q21. Enum storage.** Options:
  - default when the hull has at most 256 values at every width and the domain
    is not the whole type (recommended): `without = enum_storage` turns it
    off, `with = enum_storage` raises the limit to 4 096; every validated
    `u8`/`i8` qualifies; about 7 ms of compile time per type at 256 values;
  - opt-in only;
  - none.

  With any enum storage, the rules above (precedence, same hull at every
  width, `Clone`/`Copy` only, `Option<Wrapper>` may shrink) need confirming.
- **Q23. Narrower primitive field.** It changes `size_of`, which is API.
  Options:
  - not now (recommended): an enum with `#[repr(raw)]` gives the exact hull
    without changing the size;
  - an opt-in flag.

  Both are needed before `PLAN_1.md` Phase 7.

## Rejected alternatives

- **`assert_unchecked` instead of storage, by default.** Needs `unsafe`; it is
  ADR 0039's opt-in (U1), not the default channel.
- **Deriving `Debug`, `Hash`, `Ord` on the enum.** Doubles compile cost; traits
  go through `raw()`.

## Consequences

- User `unsafe` code that transmutes an out-of-hull primitive into an
  enum-stored wrapper (FFI, `bytemuck`, `transmute`) becomes UB; today it is
  only an invalid value. `Option<Wrapper>` can shrink. Both are observable
  layout facts and need documenting.
- Implementation: `PLAN_1.md` Phase 7, with assembly tests (ADR 0019) and a
  `without = enum_storage` negative control.

## Sources

- `PLAN_1.md` §4.4 (probes and compile costs, throwaway, deleted); the user's
  answers of 2026-11-08 (L10) and 2026-11-28 (R10 became a finding)
- ADR 0034 (niche storage measurements)
