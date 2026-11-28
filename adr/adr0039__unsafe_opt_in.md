# ADR 0039: Opt-in `unsafe` code, and where UB can arise

- Status: Accepted (not implemented); Q26-Q28 open
- Date: 2026-11-28
- Related: `PLAN_1.md` §4.5, §4.6, §5 (L14, L15), §6 (R11), §7 (Q26-Q28);
  `PLAN_9.md` B5; `src/integral.rs` (`storage_expression`, `extract`),
  `src/integral_items.rs` (`_proven`), `src/integral_within.rs` (`_within`),
  AGENTS.md ("generated code calls no `unsafe`"); ADR 0003, ADR 0004, ADR
  0019, ADR 0020, ADR 0022, ADR 0023, ADR 0024, ADR 0036, ADR 0038, ADR 0040

## Context

Generated code is safe today, and no typekin path is UB. Some optimizations
have no safe form: a hull wider than enum storage (ADR 0038) allows, removing
the zero test of `NonZero` construction after validation, and signed `/`
whose `MIN / -1` test no storage removes. The user wanted an off-by-default
setting that emits `unsafe` where it gives faster code (L14), and the places
where UB can arise documented, today and with it (L15).

## Decision

- **An opt-in key, off by default** (spelling: Q26). With it, typekin emits
  `unsafe` wherever it buys an optimization no safe form gives.
- **Every use rests on an invariant that holds in every build (R11):** a
  validation that has run, or a proof with formal evidence (ADR 0003, Q10).
  Hence:
  - `lax` with the opt-in is an error (ADR 0036);
  - a domain-aware friend's value outside its domain (possible only through
    user `unsafe`, ADR 0040 L19) becomes UB in the target;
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
  | U6 pattern-type storage                                                                                                   | `nightly` Cargo feature only; an incomplete internal rustc feature | enum storage, at any hull size                                                              |

- **U1 assumes only pure, cheap facts, never callbacks**: an assumed
  expression may not be removed when it contains a call (probe: LLVM ignores
  `x % 3 != 0`).
- **Debug builds still check.** The `debug_assert!` in `_proven` and `_within`
  stays, and each U form gets a `debug_assert!` of its fact.
- **Where UB can arise (L15):**

  | Source of an invalid value                                                                                                   | Today                                                                                                                                                                       | With the opt-in                                        |
  |------------------------------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------|
  | Wrong closure, precheck or `Within` proof (an analyzer bug)                                                                  | debug builds: the `debug_assert!` panics. Release: the invalid value is stored silently; zero into `NonZero` storage panics ("`{Type}`: zero cannot be stored")              | UB in release; debug builds still panic first          |
  | A friend's value outside its declared domain (possible only through user `unsafe`), taken through a domain-aware friendship | trusted (L19): the target may store an invalid value; zero into `NonZero` storage still panics                                                                              | UB, at construction (U2, U5) or at the first read (U1) |
  | `lax` in release (planned, ADR 0036)                                                                                         | the invalid value is stored; zero into `NonZero` storage panics                                                                                                             | not allowed: `lax` with the opt-in is an error (R11)   |
  | User `unsafe` (`transmute`, FFI, `bytemuck`) of an invalid raw                                                               | primitive storage: an invalid but defined value. `NonZero` storage: zero is already UB (Rust's validity invariant). Enum storage (ADR 0038): any value outside the hull is UB | UB for any invalid value, at the first read (U1)       |

  Zero in `NonZero` storage is UB today only through user `unsafe`; every
  typekin path panics instead (`storage_expression` uses `NonZeroX::new`).
  ADR 0003's earlier claim that a wrong proof "reaches `new_unchecked`" was
  stale (`PLAN_9.md` B5, corrected 2026-11-28).

- **ADR 0003's objections** to `assert_unchecked` (`unsafe` on every access,
  possible pessimization, correctness invisible to tests) are answered: the
  setting is opt-in; assembly tests compare it against the safe output (ADR
  0019); Miri runs over it as its own feature-gated module set (ADR 0020).

## Open questions

Needed before `PLAN_1.md` Phase 8.

- **Q26. Spelling.** Options:
  - a root key `unsafe_code = allow | deny`, default `deny` (recommended); it
    mirrors rustc's `unsafe_code` lint and stays out of profiles;
  - a `with = unsafe_code` flag, which profile bodies would also accept.
- **Q27. Which forms.** Recommendation: U1-U5 for integers; U6 later, since it
  rests on an incomplete internal feature; floats reject the key with a
  targeted diagnostic until a float form shows a measured gain; `packed`
  accepts the key as a no-op (ADR 0036, L23). Also to confirm: each U form gets
  a `debug_assert!` of its fact, and R11's consequences.
- **Q28. `#![forbid(unsafe_code)]` in the consumer.** [INFERENCE] rustc
  suppresses most lints inside external macro expansions, so `unsafe` with
  typekin's spans may not trigger the consumer's lint. Options:
  - give every generated `unsafe` the span of the user's `unsafe_code = allow`
    token, so the consumer's lint level applies, verified with a fixture crate
    (recommended);
  - leave it as is; the opt-in key is then the only record.

## Rejected alternatives

- **`unsafe` by default.** Generated code stays safe unless the user opts in.
- **`unsafe` under `lax`.** `lax`'s validation runs only in debug builds, so
  the invariant does not hold in release (R11).
- **Assuming callback results.** An assumed call may stay in the code.

## Consequences

- AGENTS.md's "generated code calls no `unsafe`" gains this exception
  (`PLAN_1.md` Phase 9).
- ADR 0024's DW3 ("a proof bug cannot become UB") holds only without the
  opt-in.
- `unsafe` core methods are still never forwarded as API (ADR 0022), even where
  typekin uses them internally.
- [INFERENCE] std's own precondition checks on `assert_unchecked`,
  `new_unchecked` and `unchecked_*` also fire when debug assertions are on.

## Sources

- `PLAN_1.md` §4.5 probe (stable 1.99.1 and nightly 1.102, x86-64,
  opt-level 2; throwaway, deleted); the user's answers of 2026-11-08 (L14,
  L15) and 2026-11-28 (R11)
- `PLAN_9.md` §1 (B5)
