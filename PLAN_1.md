# PLAN_1: check levels, operation forms, and removing checks

Status (2026-11-28): design only, nothing implemented. Written on 2026-11-08,
reworked on 2026-11-28 against the tree after three later decisions:

- ADR 0028, `panic_at = anything | arithmetic | overflow | nothing` (amended
  2026-11-28: `of` stays for `Within` friends);
- ADR 0033, the operation model of PLAN_2.md (`OpSpec`, `CoreFwd`,
  `Maker::compute`, `translate`, `Slots`, `Validation`, `StoragePlan`);
- ADR 0035, literal failure messages and `error = Name`.

The user's answer of 2026-11-28 (L44) settles how this plan relates to
`panic_at`: two keys. `enforcement` decides who checks and when; `panic_at`
decides which failures surface as `Result`. The 2026-11-08 value `total` is
`panic_at = nothing`. Decisions keep their labels (L1-L44, R1-R14, Q10-Q44);
§5 marks which ones stand, which are superseded, and by what. §9 lists every
change since 2026-11-08. Code references are to the 2026-11-28 tree. PLAN_2.md
says where each piece lands in the operation model. The bugs found by the
rework are in PLAN_9.md §1, and the second domain (`refine`) moved to PLAN_9.md
§2 (Q44).

§7 lists the open questions by the phase that needs them.

## 1. Goal

Each wrapper gets two settings (L44):

- `enforcement = lax | invariant | strict` (new; default `invariant`, L22)
  decides who checks what, and when:
  - `lax`: rustc's checks are left to rustc, as the build configures them.
    Typekin's own checks on infallible paths run only when `debug_assertions` is
    on.
  - `invariant`: rustc's checks are left to rustc. Typekin's own checks always
    run.
  - `strict`: typekin assumes rustc checks nothing, overflow and `/ 0`
    included. It checks every precondition itself, before the operation, in
    every build, and its own checks always run.
- `panic_at = anything | arithmetic | overflow | nothing` (ADR 0028, unchanged)
  decides which failures surface as `Result` instead of a panic. A function
  never changes its signature with the level: below `anything`, a form that
  would have to panic is omitted, never retyped.

| `panic_at`   | Validation | `sequential` overflow | `/ 0`, `MIN / -1` | Overflow, shift ≥ BITS |
|--------------|------------|-----------------------|-------------------|------------------------|
| `anything`   | panics     | panics                | panics            | panics                 |
| `arithmetic` | `Err`      | `Err`                 | panics            | panics                 |
| `overflow`   | `Err`      | `Err`                 | `Err`             | panics                 |
| `nothing`    | `Err`      | `Err`                 | `Err`             | `Err`                  |

Where a failure panics, `enforcement` decides who checks it:

| Failure that panics                      | `lax`                        | `invariant`                  | `strict`                   |
|------------------------------------------|------------------------------|------------------------------|----------------------------|
| validation, `sequential` overflow        | typekin, debug builds only   | typekin, every build         | typekin, every build       |
| `/ 0`, `MIN / -1` (class A, §2.1)        | rustc, every build           | rustc, every build           | typekin first, every build |
| overflow, shift ≥ BITS (class B, §2.1)   | rustc, per `overflow-checks` | rustc, per `overflow-checks` | typekin first, every build |

A failure reported as `Err` is always checked by typekin, in every build,
whatever `enforcement` says (R2). Hence at `panic_at = nothing` `strict` and
`invariant` expand alike (R14), and `lax` beside `panic_at` below `anything`
has nothing left to guard and is an error (R12). The 2026-11-08 `total`
("typekin checks first, a failure is a `Result`, nothing panics") is
`panic_at = nothing`.

Every operation that can fail, before proofs, has a checked form named and typed
as in core: `checked_op()` returns `Option<T>`, where T is the operation's value
(`Self`, or the target of the `produce` callback), and typekin never nests it
(L42, L43). `with = checked_all` adds a checked form to every other operation
too. Beside it there is exactly one regular form:

- where a trait exists (`a + b`, `-a`, `a += b`, …), the trait impl. No inherent
  method duplicates it, whatever its signature (`add()` is not generated);
- otherwise (`pow()`, `abs()`, `ilog2()`, …), the named method. It keeps its own
  value type at every setting (`ilog2()` returns `u32`); below
  `panic_at = anything` it is omitted where it can fail (ADR 0028).

A regular form's body is the computation (`Maker::compute`), followed by the
translation to the form's output (`integral_cfg::translate`). Both exist today
(ADR 0033). What remains is to write them into the form itself, with no helper
function between them (L16), and to let `enforcement` change the computation
(prechecks at `strict`) and the construction (the `lax` guard).

Stage 2: typekin knows the domain, rustc does not. At `panic_at = anything`,
proofs with formal evidence remove as many checks as they can: typekin's
validation at every `enforcement`, and at `strict` also the prechecks typekin
adds in place of rustc's. Below `anything` nothing relies on the domain (ADR
0028). Generated code is also rewritten wherever a different shape lets rustc
and LLVM see the domain, so that they remove checks themselves (§4.4).

Blind trust goes. Instead, a friend can be marked as a typekin type with a
generated domain. Construction from it is validated `Make` that skips the checks
this domain already guarantees, and the friend's value is always trusted to lie
inside its domain (§3.7).

## 2. Two kinds of checks

### 2.1 rustc's checks

Probe (throwaway, deleted): stable 1.99.1, `-O`, `-C overflow-checks=on|off`,
`-C debug-assertions=off`, on `i32`/`u32` values passed through `black_box`,
with each panic caught by `catch_unwind`.

| Operation                                                      | `overflow-checks=on`                                | `off`               |
|----------------------------------------------------------------|-----------------------------------------------------|---------------------|
| `-MIN`, `MIN.abs()`                                            | panic "attempt to negate with overflow"             | `MIN`               |
| `MIN * -1`, `MIN - 1`, `MIN.pow(2)`                            | panic                                               | `MIN`, `MAX`, `0`   |
| `0u32 - 1`                                                     | panic                                               | `u32::MAX`          |
| `1i32 << 32`, `1i32 >> 32`                                     | panic "attempt to shift … with overflow"            | `1` (amount masked) |
| `u32::MAX.next_power_of_two()`, `u32::MAX.next_multiple_of(2)` | panic "attempt to add with overflow"                | `0`                 |
| `x / 0`, `x % 0`                                               | panic                                               | panic               |
| `MIN / -1`, `MIN.div_euclid(-1)`                               | panic "attempt to divide with overflow"             | panic               |
| `MIN % -1`, `MIN.rem_euclid(-1)`                               | panic "… remainder with overflow" (although 0 fits) | panic               |
| `MIN.isqrt()`, `MIN.ilog2()`, `0.ilog2()`                      | panic                                               | panic               |
| `7u32.div_ceil(0)`, `7u32.next_multiple_of(0)`                 | panic                                               | panic               |

The following never panicked in either build:

- `MIN.wrapping_div(-1)` = `MIN` and `MIN.wrapping_rem(-1)` = `0`.
- `MIN.wrapping_neg()` = `MIN.wrapping_abs()` = `MIN`.
- `checked_div`, `checked_rem`, `checked_neg` and `checked_abs` return `None` at
  `MIN` with `-1`.
- `overflowing_div` = `(MIN, true)`, `overflowing_rem` = `(0, true)`, and
  `saturating_div` = `MAX`.
- `unsigned_abs`, `abs_diff`, `midpoint` and `signum`.
- `1.wrapping_shl(33)` = `2`.
- `u32 / NonZeroU32` and `u32 % NonZeroU32`.

So there are two classes. **Class B** panics only with `overflow-checks`;
**class A** panics in every build.

**What `MIN` needs.** No special treatment:

- `lax`, `invariant`: rustc catches `MIN / -1` and `MIN % -1` in every build, as
  it catches `/ 0`. `-MIN`, `abs(MIN)` and `MIN * -1` are ordinary class-B
  overflow.
- `strict`, and every class `panic_at` reports: `checked_div`, `checked_rem` and
  `checked_{div,rem}_euclid` return `None` for `/ 0` and for `MIN / -1` alike.
  `checked_neg`, `checked_abs`, `checked_mul` and `checked_pow` do the same for
  `MIN`. One `checked_*` per operation covers every case; `panic_at` already
  emits them (`reported`, `checked`, `src/integral_compute.rs:327-377`).
- `MIN % -1` panics in rustc and is `None` in `checked_rem`, even though the
  mathematical result 0 fits. Typekin treats it as a failure too, consistent
  with both.
- Wrapping profiles define the `MIN` results (`MIN`, `0`). Only `/ 0` is left.
- `isize::MIN` depends on the pointer width. `checked_*` handles that per
  target, and proofs hold at every width, as today.
- The closure analysis already models these cases exactly (`settle`,
  `src/zz_domain_closure.rs:673`).

`checked_*` tests once and then computes without rustc's check. At opt-level 2,
`a + b` and `a.checked_add(b)` both compile to `add; jb` (2026-11-06
observation). At opt-level 0 `checked_*` costs a call.

**Reading the build.** `cfg(overflow_checks)` is unstable (E0658,
rust-lang/rust#111466). `cfg!(debug_assertions)` is stable but independent of
`overflow-checks`; `[profile.dev] overflow-checks = false` is a valid setting.
So `lax` keys on `debug_assertions`, and no setting reads `overflow-checks`.

### 2.2 Typekin's checks

Every panic message is a literal `{Type}: {subject} {verdict}` (ADR 0035;
`Failure` rows and `Messages`, `src/zz_lib.rs:632-782`, emitted by `panic_with`,
`:605`).

| Check                                    | Where (2026-11-28)                                                                                                                                                                                                                                                                                 |
|------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Validation (`domain`, `valid` callbacks) | `_or_panic` (`Failure::Value`, `src/integral_items.rs:1106-1147`); `_result_or_panic` (`Failure::Result`, `src/integral_forward.rs:485-523`, forwards and `Sum`/`Product`); `map` (`Failure::Map`, `src/integral_items.rs:478-539`); `default_or_panic` (`Failure::Default`, `src/integral_impls.rs:454-470`); friend `Make` (`src/integral_friend.rs:844-895`). Fallible: `try_make` (`src/integral_items.rs:1057-1092`), `_or_err` (`:1149-1186`), `FromStr` (`src/integral_impls.rs:233-277`), Serde (`:280-330`, still `"invalid value"`) |
| Zero in `NonZero` storage                | `StoragePlan::storage_expression` (`Failure::Zero`, `src/integral.rs:845-872`), after validation and proofs alike; packed `src/packed.rs:780-796`                                                                                                                                                 |
| `sequential`'s overflow                  | `panicking`, `Arithmetic::Checked` arm (`Failure::Overflow`, `src/integral_compute.rs:262-305`); `Neg` the same; `counter`'s `next` always checked (`:154-175`)                                                                                                                                   |
| Proof safety nets                        | `Check::DebugOnly` (`src/zz_lib.rs:924-966`) in `_proven` (`src/integral_items.rs:1189-1213`), `_within` (`src/integral_within.rs:381-406`) and packed `make` (`src/packed.rs:780-796`); literals `typekin … violated`                                                                            |
| Compile time                             | literal macros through `try_make` (`src/zz_lit.rs:347-418`, `Failure::Literal`); `Within` proofs (`src/integral_within.rs:506`, `:605-653`); packed window proofs (`src/packed.rs:1133-1210`); `prove = [...]` (`src/integral_proof.rs:206-404`)                                                  |

### 2.3 Today's emission

- **One computation.** Every operator, every right-hand side (same type, raw
  amount, friend, facet slot), `Neg`, `Not`, `Step`, the forwards and the float
  folds go through `Maker::compute(OpRef) -> Body { tokens, fails, panics }`
  (`src/integral_compute.rs:103-173`). `translate(fails, panic_at,
  fixed_output)` (`src/integral_cfg.rs:189-206`) decides whether a form exists
  and whether a failure panics or passes on.
- **Helpers still sit between them** (PLAN_2.md W6). Facet `{Op}Rhs` impls
  inline the body (`src/integral_friend.rs:515-580`). Every other slot (same
  type, friend, raw amount) and both unary operators call a private validating
  helper, `_add`, `_neg`, `_{op}_wrapping`, `_{op}_proven`
  (`src/integral_items.rs:80-215`, `:774-794`; names from `helper_name`,
  `src/integral.rs:1429-1460`), from `make_op_impl` and `make_math_unary`
  (`src/integral_impls.rs:772-897`). Shifts and unary operators never go
  through facets.
- **Arithmetic per profile** is a column of `PROFILES`
  (`src/zz_profile_integral.rs:95-230`): `int` → `Primitive`,
  `circular`/`delta` → `PrimitiveWrapping`, `wrapping` → `WrapperWrapping`
  (`Wrapping` storage), `sequential` and `counter` → `Checked`; `point`,
  `nominal` and `limit` keep the earlier profile's, with `Primitive` as the
  fallback (`arithmetic_or`, `:407-421`). Each `Slot` carries its own
  arithmetic (`:589-599`); facet slots take their facet's profile.
- **`abs`** is a `core_int` forward, `raw.abs()`, under every profile
  (`src/zz_forward.rs:400-406`). `core_int` is off by default under every
  profile but `int` and `wrapping` (`RESTRICTED_MATH_FLAGS`,
  `src/integral_cfg.rs:1489-1513`).
- **`core_int` forwards** (`CORE_INT`, `src/zz_forward.rs:350-536`) carry a
  `Panics` column of `Never` or `Arithmetic` (`:202-209`). None checks a
  precondition before the call. The `Arithmetic` rows:
  - class B: `abs`, `pow`, `next_power_of_two`, `next_multiple_of` (overflow);
  - class A: `ilog`, `ilog2`, `ilog10`, signed `isqrt`, `div_euclid`,
    `rem_euclid`, `div_ceil`, `next_multiple_of` by 0, `saturating_div`,
    `{wrapping,overflowing}_{div,rem}{,_euclid}` by 0, every `strict_*`, and the
    nightly `funnel_*`.

  Below `panic_at = anything` (`core_fwd_form`,
  `src/integral_forward.rs:153-162`): `checked_*` (`Ret::Opt`) stay; forwards
  returning a validated `Self` or a pair are omitted; `ilog*` are omitted where
  division is checked (`overflow`, `nothing`).
- **`panic_at` below `anything`** (ADR 0028): operator bodies are an `Option`
  of the raw result passed to `_or_err`; `sequential` always uses `checked()`;
  `int` checks division from `overflow` and everything at `nothing`; wrapping
  profiles guard `/ 0`. Assignments, `map`, `_or_panic` and `_result_or_panic`
  are omitted; `of` covers `Within` friends only and `try_of` every `Make`
  friend (`src/integral_items.rs:302-391`); `proven`, `prove`, `unsafe`
  friends, `with_blind_trust`, `float_math` and `default_or_panic` are errors
  (`settle_panic_at`, `src/integral_cfg.rs:1177-1229`).
- **`Step`** (`with = range`, `src/integral_impls.rs:133-221`) overrides
  `steps_between`, `forward_checked`, `backward_checked`, `forward_overflowing`
  and `backward_overflowing`, but not `forward` or `backward`. Core's default
  (``forward_checked(..).expect("overflow in `Step::forward`")``, nightly
  `core/src/iter/range.rs:117`) therefore panics in every build with core's
  message, while the primitive's own `forward` panics only under
  `overflow-checks` and wraps otherwise. `range` requires an unvalidated,
  non-circular type (`src/integral_cfg.rs:1157-1165`).
- Integers have no `Sum`/`Product`; those flags are float-only
  (`FLOAT_ONLY_FLAGS`, `src/integral_cfg.rs:1567-1572`).
- bitflag's nested integral accepts only the default profile, so its arithmetic
  is always `Primitive` (`src/bitflag.rs:2244-2275`). The enum's
  `Shl`/`Shr<usize>` forward to the value type's shifts
  (`src/bitflag.rs:1722-1750`).
- `_eq` and `_cmp` (flags `fn_op_eq`, `fn_op_cmp`) are still emitted
  (`src/integral_items.rs:982-1053`), and nothing in the generated code calls
  them.
- Inherent duplicates of trait methods: the float `min`, `max` and `clamp`
  forwards are already left out where `Ord` exists. Bitflag's `union`,
  `intersection` and `symmetric_difference` remain (L34).
- **Bugs** found by this rework, collected in PLAN_9.md §1: shift amounts above
  `u32::MAX` truncated by `sequential` at `panic_at = anything` (B1); a missing
  helper behind `without = fn_math_*` (B2); `Step` panicking at
  `panic_at = nothing` (B3) and ignoring the profile's overflow rule at
  `anything` (B4), both because typekin leaves `forward` and `backward` to
  core's always-panicking default.

## 3. The levels

### 3.1 Who checks what

| Check                                                                                    | `lax`                        | `invariant`  | `strict`                   |
|------------------------------------------------------------------------------------------|------------------------------|--------------|----------------------------|
| Validation on infallible paths                                                           | debug builds only            | always       | always                     |
| Validation on fallible paths (`checked_*`, `try_*`, `_or_err`, parsing, Serde, literals) | always                       | always       | always                     |
| `sequential`'s overflow check where it panics                                            | debug builds only            | always       | always                     |
| rustc class B (overflow, shift ≥ BITS, `neg`/`abs`/`pow`, `next_power_of_two`)           | rustc, per `overflow-checks` | same         | typekin first, every build |
| rustc class A (`/ 0`, `% 0`, `MIN / -1`, `MIN % -1`, `ilog*` ≤ 0, `isqrt` < 0, …)        | rustc, every build           | same         | typekin first, every build |
| Every class `panic_at` reports as `Err`                                                  | typekin, every build         | same         | same                       |
| Zero in `NonZero` storage                                                                | always                       | always       | always                     |
| Compile time (literal macros, `Within`/packed constants, `prove`)                        | always                       | always       | always                     |
| `_proven`/`_within` safety net                                                           | debug builds                 | debug builds | debug builds               |

### 3.2 Profiles, `enforcement` and `panic_at` are separate axes

The profile decides what overflow means. `enforcement` decides who checks it,
and when. `panic_at` decides whether a failure is a panic or an `Err`. At
`panic_at = anything`:

| Profile                         | Overflow means           | `lax`                                                                    | `invariant`             | `strict`                                  |
|---------------------------------|--------------------------|--------------------------------------------------------------------------|-------------------------|-------------------------------------------|
| `int` (and `point`, `limit`)    | an error, rustc's        | `lhs + rhs`; validation in debug builds                                  | `lhs + rhs`; validation | `checked_add` → failure; validation       |
| `sequential`, `counter`         | an error, typekin's      | `if cfg!(debug_assertions) { checked_add → failure } else { lhs + rhs }` | `checked_add` → failure | `checked_add` → failure                   |
| `circular`, `delta`, `wrapping` | wrapping, never an error | `wrapping_add`                                                           | `wrapping_add`          | `wrapping_add`                            |
| `int`, `/`                      |                          | `lhs / rhs`                                                              | `lhs / rhs`             | `checked_div` → failure                   |
| wrapping profiles, `/`          |                          | `wrapping_div`; rustc panics on 0                                        | same                    | `rhs == 0` → failure, else `wrapping_div` |

Below `anything`, `compute` already emits the right column for the classes
`panic_at` reports (`reported`, `src/integral_compute.rs:327-358`); `strict`
adds the check-first forms only for the classes that still panic, and
`enforcement` does not change a class reported as `Err` (R2).

- At `strict`, `int` and `sequential` arithmetic emit the same checks. The two
  profiles still differ in their preset flags: `sequential` turns off `Mul`,
  `Div` and the others.
- `counter`'s `next` uses checked arithmetic under every profile already; at
  `lax` its validation is guarded like any operator's, and `saturating_next`
  stays unguarded (R2).
- No setting contradicts a profile. The 2026-11-06 idea of profiles as presets
  of the level (A2) is dropped.

### 3.3 Forms of an operation

An operation has two forms for each right-hand-side kind (same type, raw amount,
friend, facet slot). Both start from the computation (§3.2, §3.4), which gives
`T` or a failure. The computation is written into each body, not into a function
of its own (L16):

| Form           | Returns                                                                                   | Behavior                                                                                                                       |
|----------------|-------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------|
| Regular form   | `T` at `panic_at = anything`; below it `Result<T, E>` for operators, or omitted (§3.6)    | The trait impl (`impl Add`) where a trait exists, the named method (`pow()`) otherwise: the computation, then the translation. |
| `checked_op()` | `Option<T>`                                                                               | Checks every precondition first and validates, at every setting, and never panics (R2). Named as in core (L42).                |

- **T** is the form's value type. For an operator it is `Self`, the type the
  operator already produces (a bitflag's `Flag | Flag` gives the value type), or
  the `produce` target (`OperatorOutput`, `src/zz_conv.rs:81-140`, root and
  facet slots). A named form keeps its own type: `Self` for `pow`, `u32` for
  `ilog2`, `(Self, bool)` for `overflowing_add` (L12).
- **E** is `Option<Raw>`, or the generated error under `error = Name` (ADR
  0028, ADR 0035).
- **An operation can fail** exactly when its computation still contains a
  typekin check that reports failure (`Body::fails`). Checks left to rustc at
  `lax` and `invariant` are panics inside the computation and do not count, and
  neither do `lax`'s guarded checks (L40).
- **One regular form (L11).** Where a trait exists, the trait impl is the
  regular form, and no inherent method duplicates it, whatever its signature:
  there is no `add()` beside `impl Add`. Method-call syntax prefers inherent
  methods, so a duplicate would make `a.add(b)` and `a + b` behave differently.
  The tree already complies, apart from L34's bitflag exception.
- **No nesting.** `checked_op` returns `Option<T>` at every setting (R9).
- **Stability.** Whether a checked form exists never depends on a proof (R4),
  and no signature depends on one (L29, §5).
- **Constness.** Trait impls are `const` only with `konst = nightly`. Today's
  `checked_*` forwards are stable `const fn`s that take `Self`; whether they
  stay so once they dispatch on every right-hand side is Q42.
- **Dispatch.** Operators dispatch on the right-hand-side type through trait
  impls, so a `checked_add` for every right-hand side is a generic
  `checked_add<R>` with a trait per right-hand side (Q42). Facets already
  generate `#[doc(hidden)]` `{Op}Rhs` traits with `fn op(lhs, rhs) ->
  Self::Output` and a blanket `impl<T: {Op}Rhs> {Op}<T>`
  (`src/integral_friend.rs:452-671`). Plan: the `{Op}Rhs` impl for each
  right-hand side holds the body of the regular form and of `checked_op`, and
  `Add<T>` and `AddAssign<T>` forward to it. Wrappers without facets go through
  the same machinery, from the slot list that already describes both paths
  (PLAN_2.md W6). Unary operators and raw shift amounts keep their own trait
  impl, with the body inline.
- **Removal** follows the existing convention: each named form is a
  `zz_lib::Forward`, removed with `without = fn_pow` or
  `without = fn_checked_add` (removal keys: PLAN_2.md W11).
- **No operation helpers (L16).** The helpers only deduplicate. They have
  validated every call since the first commit (`ce1d57a`), so chaining them
  never deferred validation; ADR 0022 records "validate only the final value of
  a chain" as rejected, with `map`/`try_map` covering that need. The helpers
  go, and so do the `fn_math_*` flags that switch them (and PLAN_9.md B2).

### 3.4 `strict`: check first, per operation

At `strict`, each operation whose failure still panics (§1) checks first:

| Operation                                                                  | Check-first form                                        |
|----------------------------------------------------------------------------|---------------------------------------------------------|
| `+ - *`                                                                    | `checked_*`                                             |
| `/ %` (`int`, `sequential`)                                                | `checked_div`, `checked_rem`                            |
| `/ %` (wrapping profiles)                                                  | `rhs == 0` → failure, else `wrapping_*`                 |
| `<< >>` (`usize` amount)                                                   | `rhs > u32::MAX` → failure, then `checked_shl`/`checked_shr` (as `checked()` does today) |
| `Neg`, `abs`, `pow`                                                        | `checked_neg`, `checked_abs`, `checked_pow`             |
| signed `isqrt`, `ilog`, `ilog2`, `ilog10`                                  | `checked_isqrt`, `checked_ilog*`                        |
| `div_euclid`, `rem_euclid`                                                 | `checked_*_euclid`                                      |
| `next_power_of_two`, `next_multiple_of`                                    | `checked_next_power_of_two`, `checked_next_multiple_of` |
| `div_ceil`, `saturating_div`, `{wrapping,overflowing}_{div,rem}{,_euclid}` | `rhs == 0` → failure first                              |
| `strict_*`                                                                 | `checked_*` → typekin failure (L39)                     |
| `funnel_shl`, `funnel_shr` (nightly)                                       | `n < BITS` first                                        |
| `Step::forward`, `Step::backward`                                          | `forward_checked` → typekin failure (R13)               |

A failure panics with `Failure::Arithmetic` ("operation has no result (overflow
or division by zero)") or `Failure::Overflow`, as the class `panic_at` would
report names it; no new message (ADR 0035).

These cannot panic: bitwise operators and `!`, `wrapping_*` without division,
`saturating_*` without division, `checked_*`, `overflowing_*` without division,
`midpoint`, `unbounded_sh*`, `rotate_*`, `abs_diff`, `unsigned_abs`,
`carrying_*`, and conversions. Validation still applies to all of them.

Floats: rustc's float arithmetic never panics, so for floats `strict` behaves
like `invariant` (L23).

### 3.5 What `lax` guards

- **Guarded (debug builds only):** validation on infallible paths. That covers
  operators, `Neg`, `core_int` forwards and `_result_or_panic`, friend
  `Make`/`of`, `map`, `default_or_panic` and `counter`'s `next`.
  `sequential`'s overflow check is guarded too.
- **Never guarded:** every fallible API (`checked_*` forms, `try_make`,
  `try_map`, `try_of`, `_or_err`, `saturating_next`, parsing, Serde, literal
  macros), zero in `NonZero` storage (`NonZeroX::new` is the only safe path), a
  NaN-free float's NaN rejection (L37), and compile-time checks.
- **Emission:** `cfg!(debug_assertions)`, not `#[cfg]`, so both branches
  type-check in every build. Under `lax`, `_or_panic` takes `_proven`'s shape:
  a `Check` passed to `Maker::construction` that emits `debug_assert!` with the
  check's own `Failure` literal, then constructs (PLAN_2.md W10).
- `cfg!` expands in the crate that declares the type, so the guard follows that
  crate's settings. Cargo builds dependencies with the same profile unless
  per-package overrides say otherwise.
- Below `panic_at = anything` every validation is on a fallible path, so `lax`
  would guard nothing; that combination is an error (R12).

In release builds, a `lax` value can lie outside its domain. That is not UB,
because without `unsafe_code = allow` generated code calls no `unsafe` (§4.6,
R11). But anything derived from the domain can then be wrong:

- float `core_float` query constants (`is_normal`, `is_finite`, …);
- closure-proof results.

Two consequences are closed off. A NaN-free float rejects NaN in every build
(L37), so `Eq`, `Ord` and `Hash` stay sound. A `lax` type publishes no domain
(L38), so `Within` targets, domain-aware friends and packed windows never rely
on it. Reading a `lax` field of a packed record is Q40.

### 3.6 From the computation to the regular form

This covers every operator trait typekin implements (`Add`, `Sub`, `Mul`, `Div`,
`Rem`, `BitAnd`, `BitOr`, `BitXor`, `Shl`, `Shr`, `Neg`, `Not`, each `*Assign`,
and `Step`) for every right-hand side, and every named form without a trait,
such as the `core_int` forwards `pow`, `abs`, `ilog2`, `rotate_left` and
`wrapping_add`.

```rust
// One impl per right-hand side; `Add<T>` and `AddAssign<T>` forward to it.
impl AddRhs<W> for Rhs {
    type Output = Out;

    #[inline(always)]
    fn add(lhs: W, rhs: Rhs) -> Out {
        // `Maker::compute` (§3.2, §3.4) and the construction it ends in,
        // then the translation to `Out`.
    }
}
```

The translation is today's `translate(fails, panic_at, fixed_output)`
(`src/integral_cfg.rs:189-206`); `enforcement` does not enter it:

| Operation                   | `panic_at = anything`  | below `anything`                                                                     |
|-----------------------------|------------------------|--------------------------------------------------------------------------------------|
| cannot fail (gives `T`)     | `T`                    | `T`                                                                                  |
| can fail                    | `T`, panic on failure  | operators: `Result<T, E>`; forms with a fixed output (named forms, `*Assign`, `Step`, `map`) omitted |

- **Traits that fix the output to `T`:** each `*Assign`, which returns `()`, and
  `Step::forward`/`Step::backward`. Below `anything` they exist only where the
  operation cannot fail (R8, R13).
- **Not a profile.** Profiles describe numbers: wrapping, a delta, a sequence.
  Panicking is runtime and language behavior (L13). Under this plan `sequential`
  only makes overflow a failure of the computation (R1); `panic_at` decides how
  that failure surfaces.
- **Per right-hand side.** `Percent / Percent` and `Percent / u8` are separate
  `{Op}Rhs` impls with separate bodies, so a facet slot's `produce` can give
  each its own `Output`.
- **Bitflag.** The enum's `Shl`/`Shr<usize>` forward to the value type's
  operators and take their `Output`.
- **Constness.** The translation (`match`, panic) is valid in `const`. Constness
  follows the `konst_*` flags, as today.
- [INFERENCE] The unwrap of a computation that always gives `Ok` folds away at
  opt-level ≥ 1. Phase 2's assembly tests check it.

Worked example: `struct Foo(u32)` with no domain and no callbacks, profile
`int`:

| Operation          | `invariant`, `panic_at = anything`                  | `strict`, `panic_at = anything`                | `panic_at = nothing`                      |
|--------------------|-----------------------------------------------------|------------------------------------------------|-------------------------------------------|
| `a / b`            | `Foo`; rustc panics on `/ 0` in every build         | `Foo`; typekin panics on `/ 0`                 | `Result<Foo, Option<u32>>`; `Err(None)` on `/ 0` |
| `a + b`            | `Foo`; rustc panics on overflow or wraps, per build | `Foo`; typekin panics on overflow, every build | `Result<Foo, Option<u32>>`; `Err(None)` on overflow |
| `a & b`, `!a`      | `Foo`                                               | `Foo`                                          | `Foo`: nothing can fail                   |
| `a /= b`, `a += b` | present                                             | present                                        | absent (R8)                               |
| `a.ilog2()`        | `u32`; rustc panics on 0                            | `u32`; typekin panics on 0                     | absent; `checked_ilog2` remains           |
| `a.checked_div(b)` | `Option<Foo>`; `None` on `/ 0`                      | the same                                       | the same                                  |

**Default API.** The defaults are `invariant` (L22) and `panic_at = anything`,
so a regular form keeps returning `T` and panics on failure, as today, and a
wrapper behaves like its raw value (L27, PHILOSOPHY.md). README, the examples
and the `src/e2e` tests keep their `a + b`.

### 3.7 Friends with a typekin domain, replacing blind trust

Blind trust goes (L17). Today it spans:

- `Capability::Unsafe` and its `implies` row (`src/zz_friend.rs:69`, `:82`,
  `:117-128`); the integral and text sites that accept it (`:164-223`); the
  `unsafe trait`/`unsafe impl` protocol emission (`:735-910`) and standalone
  `friends` (`src/friendship.rs:475-521`; `constructor` has none);
- `with_blind_trust` (`IntegralFlag::WithBlindTrust`,
  `src/integral_cfg.rs:1924`, `:2030`; `TextFlag::WithBlindTrust`,
  `src/text.rs:101`, `:113`) and the `_blind_trust` constructors
  (`src/integral_items.rs:1214-1243`; `src/text.rs:1176-1219`), with
  `zz_hide::blind_trust_visibility` (`src/zz_hide.rs:312-322`) and
  `IntegralName::BlindTrust`;
- the `Within`-beside-`unsafe` diagnostic (`check_within`,
  `src/zz_friend.rs:496-518`) and `settle_panic_at`'s rejection of both;
- `examples/my_blind_trust.rs` and its expansion; the e2e fixtures and tests
  `fx_`/`test_` `bitflag`, `friendship`, `integral`, `integral_generic`,
  `messages` and `text`; the unit tests `t_bitflag`, `t_friendship`,
  `t_integral`, `t_integral_within` and `t_text`; `src/lib.rs` docs; AGENTS.md
  and PHILOSOPHY.md passages.

The replacement is a per-friend annotation that says "this friend is a typekin
type with a typekin-generated domain" (L18; spelling Q32):

- **A property of the friend, not a capability.** It applies to whatever the
  friend can do: construction (`Make`) and, where Q31 finds a use, the
  right-hand side of `Math` and `Bit`.
- **Construction is domain-aware validated `Make`.** The target skips every
  check the friend's domain already guarantees and validates the rest. Nothing
  has to be contained, and partial overlap is not an error. Below
  `panic_at = anything`, construction through it is `try_of`, and `of` keeps
  taking `Within` friends only (ADR 0028).
- **The friend's domain is always trusted (L19).** Typekin never checks what
  that domain guarantees, even when user `unsafe` code built an invalid friend
  value: with a friend domain of `1..4`, the target never tests for 0. Two
  limits:
  - the safe storage path still tests zero for `NonZero` storage
    (`NonZeroX::new`). LLVM folds that test where the friend's storage tells it
    the value is not zero (§4.4), and under `unsafe_code = allow`, U2 removes
    it;
  - a `lax` friend publishes no domain (L38), so the annotation rejects it.
- **Where the domain comes from.** Every integral wrapper, bitflag value types
  included, already publishes hidden `__TYPEKIN_WITHIN_V1_*` constants for
  `Within` (ADR 0024; `make_within_source`, `src/integral_within.rs:83-156`).
  - A friend without them (not a typekin type, or `without = within_source`)
    fails to compile at the annotation.
  - A friend whose form is opaque (`Opaque`, `src/zz_domain_within.rs:86-160`:
    callbacks, lenses, caps) gets full validation, apart from what its 8-bit
    table proves.
- **How checks are skipped** is open (Q31).
- **`Within`** is the case where nothing is left to check, plus the requirement
  that nothing is (Q33).
- **`Make` only where it makes sense (L20).** A capability implies `Make` only
  when the capability can already reach the friend's value through valid
  operations, so that `Make` adds no power. Q30 confirms each row (today's
  per-site tables: `src/zz_friend.rs:164-255`):

  | Capability                           | Today                       | Proposal     | Reason                                                                                                                                                                                   |
  |--------------------------------------|-----------------------------|--------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
  | root `Math` (integral)               | implies `Make` and `Bit`    | keep         | `0 + friend` or `1 * friend` already builds the friend's value; `Make` validates either way                                                                                              |
  | root `Math` (float)                  | implies `Make`              | keep         | as above                                                                                                                                                                                 |
  | root `Bit` (integral, bitflag value) | does not                    | imply `Make` | `0 \| friend`, `0 ^ friend` or `!0 & friend` builds it the same way; a bitflag value's domain always contains 0                                                                          |
  | `Rel`                                | does not                    | do not imply | comparing is not producing: a type that compares against the wrapper need not be one it is built from. ADR 0008: "Do not grant operations merely because a conversion exists"           |
  | `Within`                             | implies `Make`              | keep         | it only changes how `Make` constructs                                                                                                                                                    |
  | facet `Math`/`Bit`                   | do not                      | do not imply | `Make` is wrapper-wide while facets are per operator slot (ADR 0010). Facets serve pairs like a point and its offset, where building a point from an offset is the mistake they prevent |
  | bitflag root `Bit` (enum-left)       | does not                    | do not imply | the enum's values are its variants; building the enum from a friend has no meaning                                                                                                       |
  | text self-only `Rel`                 | n/a                         | no           | the friend is the type itself                                                                                                                                                            |
  | the typekin-domain annotation        | n/a                         | no           | it is a property of the friend: it changes how `Make` works where a capability provides `Make`                                                                                           |

  The identity argument for `Math` and `Bit` needs the identity (0, 1 or all
  ones) to be valid in the target's domain. `Math` has implied `Make` without
  that condition since ADR 0008.
- **Text** loses blind trust without a replacement until Phase 10. A text friend
  with a typekin text domain is part of that phase. [INFERENCE] Text's `Rel`
  on `Self` generates nothing today: comparisons come from `make_comparison`
  (`src/text.rs:902-940`) unconditionally.

### 3.8 Two domains: moved to PLAN_9.md

L28 and L30 gave a type a second, accepted domain (`refine`), so that a consumer
could optimize before a signature changed at `total`. Under L44 and ADR 0028 no
signature depends on a proof, so the user moved `refine` to future work on
2026-11-28 (Q44). PLAN_9.md §2 keeps its design, Q38 and its work list.

## 4. Stage 2: removing checks

### 4.1 What a proof can remove

All obligations must hold at every pointer width, for valid operands. Proofs
apply only at `panic_at = anything` (ADR 0028).

| Check                           | Proof obligation                                                 | Emitted once proven                                                                                | Today                                                    |
|---------------------------------|------------------------------------------------------------------|----------------------------------------------------------------------------------------------------|----------------------------------------------------------|
| Result validation               | closure (`ResolvedDomain::closure`)                              | `_proven`                                                                                          | yes; on by default for `u8`/`i8`                         |
| Overflow precheck               | the hull of exact results fits the type                          | `wrapping_*`: same value on the proven range, no rustc check in any build                          | no                                                       |
| `/ 0`, `% 0` precheck           | the divisor's domain excludes 0 (same-type right-hand side only) | unsigned `NonZero` storage: `lhs / rhs_nonzero` (`u32: Div<NonZeroU32>`); otherwise `wrapping_div` | no                                                       |
| `MIN / -1`, `MIN % -1` precheck | lhs excludes `MIN`, or rhs excludes `-1`                         | as the row above                                                                                   | no                                                       |
| `-x`, `abs(x)` overflow         | the domain excludes `MIN`                                        | `wrapping_neg`, `wrapping_abs`                                                                     | structural proofs remove validation only                 |
| `ilog*`, `isqrt` argument       | domain ⊆ `1..` (`ilog*`) or `0..` (`isqrt`)                      | the plain call                                                                                     | no                                                       |
| `next_power_of_two` overflow    | maximum ≤ 2^(BITS-1)                                             | the plain call                                                                                     | no                                                       |
| `next`'s validation             | `successor_closed`                                               | no validation                                                                                      | yes (`src/zz_domain_closure.rs:363-371`)                 |
| Shift amount, `pow` exponent    | the right-hand side is a raw `usize`/`u32`: never provable       | n/a                                                                                                | n/a                                                      |

- Where the emitted form keeps rustc's own class-A test (signed `/`, `ilog*`,
  `isqrt`), that test can no longer fire. LLVM removes it only when the storage
  type tells it why (§4.4):
  - `NonZero` storage removes the zero test;
  - the signed `MIN / -1` test goes only when the storage excludes `MIN` from
    the dividend or `-1` from the divisor.
- Raw and friend right-hand sides only have `Rhs::Full`, as today: a friend's
  domain is not visible at expansion.
- At `invariant`, rustc's checks stay as written even when no overflow is proven
  (Q13).
- A proof never changes a signature (L29): it changes how a form is computed,
  and adds the "Cannot fail validation" doc line.

### 4.2 Evidence

Proofs need formal evidence; tests serve only as regression checks (D9). Q10
chooses the method.

- The new obligations in rows 3-7 of §4.1 are membership and sign tests on
  intervals, far simpler than the hull rules.
- Row 2 reuses the hull rules (`corners`, `rem_hull`, the bit hulls, `unary`,
  `settle`; `src/zz_domain_closure.rs:673-1015`).
- The analysis computes on exact integers: `Int` is a sign plus a `u128`
  (`src/zz_values.rs:475`), and type bounds enter only through `IntTy`.
- Tools on this machine (2026-11-28): z3, cvc5, bitwuzla and Kani are not
  installed.

### 4.3 Budget

Cost depends on interval count, not value count (§8). Proposal:

- Proofs are on by default at every width when each operand's domain has at most
  8 intervals at every width.
- `with = proven` goes up to `MAX_INTERVALS = 16`
  (`src/zz_domain_closure.rs:32`).
- `without = proven` turns proofs off; `prove = [...]` implies them; below
  `panic_at = anything` both stay errors (ADR 0028).
- Memoize closure questions per type only if measurements justify it
  (`ProofMemo`, `src/integral_proof.rs:48`, already memoizes per type).

### 4.4 Storage that tells rustc and LLVM the domain

Typekin can also rewrite generated code so that rustc and LLVM see part of the
domain, and LLVM then removes checks by itself. That includes rustc's own
class-A tests, which no safe code can remove otherwise (§4.1), and bounds checks
in the user's code, which typekin's proofs never reach.

Without `unsafe` (`assert_unchecked`, `unreachable_unchecked`, `new_unchecked`;
§4.5 covers the opt-in), there are two channels:

- **The storage type's validity range.** rustc passes it to LLVM as `range` on
  parameters and `!range` on loads, so it survives calls and memory.
- **A branch that dominates the use inside one inlined body**, such as a
  validation that has just run. This already happens today, and the fact is lost
  at the next store or call.

So the knowledge has to live in the storage type. It is chosen where `NonZero`
storage is chosen today (`Cfg::requires_non_zero_storage`,
`src/integral_cfg.rs:368-374`) and emitted through `StoragePlan` and its `Base`
(`src/integral.rs:770-905`), the only path that reads or writes the value field
(ADR 0033).

Probe (throwaway, deleted): stable 1.99.1, x86-64, `#[no_mangle]` functions,
assembly read at opt-levels 1 and 2, which gave the same results:

| Storage                                                      | Code                                                    | Result                                      |
|--------------------------------------------------------------|---------------------------------------------------------|---------------------------------------------|
| enum `#[repr(u8)]`, discriminants `1..=100`, passed by value | `1 <= raw && raw <= 100`                                | folded to `true`                            |
| same, loaded from `&[Pct]`                                   | same                                                    | folded; only the slice bounds check remains |
| same                                                         | `a + b <= 200` (as `u16`), `a / b <= 100`               | folded to `true`                            |
| same                                                         | `x / raw`                                               | no zero test (`divb` alone)                 |
| same                                                         | `[u8; 101][raw]` in user code                           | no bounds check                             |
| same                                                         | safe construction `match raw { 1 => V1, …, _ => None }` | `lea; cmp; cmov`: one range test            |
| enum `#[repr(u32)]`, `1..=34`                                | `x / raw`                                               | no zero test; `size_of` stays 4             |
| enum `#[repr(i8)]`, `-127..=0`                               | `raw / b` after testing `b != 0`                        | the `MIN / -1` test is gone                 |
| `NonZeroU32`, `NonZeroI32`                                   | `x / b.get()`                                           | no zero test; signed keeps `MIN / -1`       |
| `NonZeroI32` holding `raw ^ MIN`, divisor `NonZeroI32`       | `raw / b`                                               | no test at all                              |
| `NonZeroU32` holding `raw - 1000`                            | `raw != 1000`                                           | folded to `true`                            |
| `u8` field widened to `u32`                                  | `a + b <= 510`                                          | folded to `true`                            |
| plain `u32`                                                  | `a / b`                                                 | zero test and panic call remain             |

`size_of::<Option<Pct>>()` is 1: the values outside the enum become niches.

Compile cost of enum storage, measured with rustc only (no typekin expansion).
Each of 20 types has `make`, `raw` and one use; the enum derives only `Clone`
and `Copy`. Extra time per type over plain storage:

| Values in the enum | opt-level 0 | opt-level 2 |
|--------------------|-------------|-------------|
| 256                | 7.4 ms      | 7.0 ms      |
| 1 024              | 32 ms       | 45 ms       |
| 4 096              | 172 ms      | 315 ms      |

For comparison, typekin's expansion of one type takes about 6 ms (§8). Deriving
`Debug`, `Hash`, `Ord` and the like on the enum roughly doubled the 4 096 row,
so traits go through `raw()` instead.

Encodings:

| Encoding                                                           | LLVM learns             | Cost                                                | Layout                                                  |
|--------------------------------------------------------------------|-------------------------|-----------------------------------------------------|---------------------------------------------------------|
| Enum, `#[repr(raw)]`, one variant per value of the hull `[lo, hi]` | the exact hull          | compile time grows with the hull; reads free (`as`) | size, alignment and scalar ABI unchanged; niches appear |
| `NonZero` (today)                                                  | `raw != 0`              | none                                                | unchanged                                               |
| Niche storage (ADR 0034, opt-in): one excluded value mapped onto 0 | `raw != e`              | one encode per write, one decode per read           | unchanged; `Option<W>` keeps W's size                   |
| Narrower primitive field (`u8` for a `u32` domain in `0..=255`)    | the narrow type's range | none                                                | **`size_of` changes**                                   |

Rules if adopted:

- **One storage type per wrapper.** Precedence (ADR 0034): enum, which subsumes
  `NonZero` when the hull excludes 0; then `NonZero`; then niche storage
  (opt-in); then `Wrapping`. Wrapping arithmetic works on the raw value either
  way. Each is a `Base` arm (PLAN_2.md W10).
- **The enum covers every value of the hull, holes included.**
  - Holes stay validation's job.
  - A value outside the hull cannot be stored at all. That test runs on every
    construction path, domain-aware friends included, and folds where the
    friend's domain implies it. It is never guarded (as for zero in `NonZero`
    storage under `lax`, §3.5).
- **Same hull at every pointer width**, or no enum storage
  (`ResolvedDomain::hull`, `same_hull`: PLAN_2.md W12).
- **Existing rewritten-storage rules carry over:** a private field, no
  `AsRef<raw>` (`settle_as_ref`, `src/integral_cfg.rs:1003-1015`), and `raw()`
  returns the primitive. Traits on the wrapper go through `raw()`; the enum
  derives only `Clone` and `Copy`.
- **Bitflag value types** need an explicit opt-in in the nested
  `integral = [..]` (ADR 0033 D0.5, PLAN_2.md D0.5).
- **`repr` support.** `#[repr(u128)]`, `#[repr(i128)]` and `#[repr(usize)]`
  enums compile on stable 1.99.1. Check against `rust-version` 1.97.
- **Catch.** User `unsafe` code that transmutes an out-of-hull primitive into
  the wrapper (FFI, `bytemuck`, `transmute`) becomes UB; today it is only an
  invalid value. `Option<Wrapper>` can shrink. Both are observable layout facts
  and need documenting.
- **Limits.** LLVM learns one interval plus single excluded values, and nothing
  at opt-level 0. Holes, `mul`, callbacks and closure under an operation remain
  typekin's proofs. No signature depends on what LLVM folds.

### 4.5 Opt-in `unsafe` (`unsafe_code = allow`)

This is off by default (Q26). With it, typekin emits `unsafe` code wherever
`unsafe` buys an optimization that no safe form gives. Each use rests on an
invariant that holds in every build: either a validation that has run, or a
proof with formal evidence (Phase 5). `lax` cannot be combined with it (R11).
Below `panic_at = anything` nothing is proven, so only U1, U2 and U5 apply
there.

Probe (throwaway, deleted): stable 1.99.1 unless noted, x86-64, opt-level 2:

| Code                                                                                                         | Safe form                                            | With `unsafe`                                                                                  |
|--------------------------------------------------------------------------------------------------------------|------------------------------------------------------|------------------------------------------------------------------------------------------------|
| `u32` domain `1..=1_000_000` (too wide for enum storage): `a / b <= 1_000_000`, `a.checked_add(b).is_some()` | LLVM cannot know it (plain `u32`: `not; cmp; setbe`) | folded to `true`, with `assert_unchecked` on each `raw()` read                                 |
| `x / b`, `b` from that domain                                                                                | zero test and panic                                  | `divl` alone                                                                                   |
| `NonZero` result of `a * 4`, `a` proven in `1..=1000`                                                        | `shl; test; je` and a panic path                     | `lea` alone (`new_unchecked`, or the assumption on `a`)                                        |
| `a.unchecked_add(1) > a`, no overflow proven                                                                 | `wrapping_add`: `cmp; setne`                         | folded to `true` (no signed wrap)                                                              |
| signed `a / b`, `a != MIN` and `b != 0` proven                                                               | two tests and two panic paths                        | `cltd; idivl` alone                                                                            |
| `x % 2 == 0` with `x % 4 == 0` assumed (`mul(4)`)                                                            | n/a                                                  | folded to `true`                                                                               |
| `x != 3` with `x % 3 != 0` assumed                                                                           | n/a                                                  | not folded: LLVM ignores this fact                                                             |
| `unchecked_shl(n)` with `n < 32`                                                                             | n/a                                                  | `shll` alone; compiles on stable                                                               |
| nightly 1.102 `pattern_type!(u32 is 1..=100)`                                                                | n/a                                                  | range folded at parameters; `Option<P>` is 4 bytes; building and reading it needs `transmute` |

Forms:

| Form                                                                                                                      | Where                                                              | Replaces                                                                                    |
|---------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------|---------------------------------------------------------------------------------------------|
| U1 `assert_unchecked(fact)` on every `raw()`/`get_raw` read; pure facts only: the hull, single excluded values, `mul(2^k)` | every validated integer wrapper                                    | enum storage's role for LLVM (§4.4), at any hull size; enum storage remains only for niches |
| U2 `NonZero::new_unchecked`                                                                                               | construction after validation, or of a proven result               | the safe constructor's zero test (`storage_expression`, `src/integral.rs:845-872`)          |
| U3 `unchecked_add`/`sub`/`mul`/`shl`/`shr`                                                                                | operations proven free of overflow, shift amounts proven < BITS    | `wrapping_*`; adds no-wrap facts                                                            |
| U4 `assert_unchecked` before signed `/` and `%`                                                                           | divisor proven ≠ 0 and `(MIN, -1)` proven impossible               | rustc's class-A tests, which no safe form removes (§4.1)                                    |
| U5 `transmute` from the raw value                                                                                         | enum storage construction after validation                         | the `match`                                                                                 |
| U6 pattern-type storage                                                                                                   | `nightly` Cargo feature only; an incomplete internal rustc feature | enum storage, at any hull size                                                              |

- **U1 assumes only pure, cheap facts, never callbacks.** An assumed expression
  may not be removed when it contains a call.
- **Debug builds still check.** The `debug_assert!` in `_proven` and `_within`
  stays, and each U form gets a `debug_assert!` of its fact, so debug builds
  panic before reaching UB. [INFERENCE] std's own precondition checks on
  `assert_unchecked`, `new_unchecked` and `unchecked_*` also fire when debug
  assertions are on.
- **ADR 0003's objections** to `assert_unchecked` were `unsafe` on every access,
  possible pessimization of unrelated code, and correctness invisible to
  typekin's tests. The answers here:
  - the setting is opt-in;
  - the assembly tests compare it against the safe output, so a pessimization
    shows up;
  - Miri runs over it (Phase 8).

### 4.6 Undefined behavior: today and with the opt-in

Today generated code is safe, and no typekin path is UB. An invalid state ends
one of these ways:

| Source of an invalid value                                                                                                   | Today                                                                                                                                                                       | With `unsafe_code = allow`                             |
|------------------------------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------|
| Wrong closure, precheck or `Within` proof (an analyzer bug)                                                                  | debug builds: the `debug_assert!` panics. Release: the invalid value is stored silently; zero into `NonZero` storage panics ("`{Type}`: zero cannot be stored")              | UB in release; debug builds still panic first          |
| A friend's value outside its declared domain (possible only through user `unsafe`), taken through a domain-aware friendship | trusted (L19): the target may store an invalid value; zero into `NonZero` storage still panics                                                                              | UB, at construction (U2, U5) or at the first read (U1) |
| `lax` in release (planned, §3.5)                                                                                             | the invalid value is stored; zero into `NonZero` storage panics                                                                                                             | not allowed: `lax` with the opt-in is an error (R11)   |
| User `unsafe` (`transmute`, FFI, `bytemuck`) of an invalid raw                                                               | primitive storage: an invalid but defined value. `NonZero` storage: zero is already UB (Rust's validity invariant). Enum storage (§4.4): any value outside the hull is UB    | UB for any invalid value, at the first read (U1)       |

- **Correction.** ADR 0003 ("Rejected alternatives", line 77) says that a wrong
  proof with `NonZero` storage "reaches `new_unchecked`, i.e. UB". That is
  stale: `storage_expression` builds `NonZero` storage with `NonZeroX::new` and
  panics on zero, so a wrong proof panics there. Phase 0 fixes the ADR.
- **Zero in `NonZero` storage today** is UB only through user `unsafe` code;
  every typekin path panics instead. With the opt-in, typekin's own paths can
  reach UB, as the table lists.

## 5. Decisions

From the user, 2026-11-08, with their status on 2026-11-28. "Stands" means the
decision holds as written; a superseded decision names what replaced it.

- **L1.** Levels: `lax`, `invariant` (the user's "auto"), and a strict end, the
  user's "pedantic". *L25 split the strict end into `strict` and `total`; L44
  makes `total` a `panic_at` setting.*

- **L2.** The middle level leaves rustc's checks to rustc and always runs
  typekin's checks. *Stands.*

- **L3.** `lax` treats rustc's checks like the middle level and guards typekin's
  checks with `debug_assertions`. *Stands.*

- **L4.** The strict end always runs typekin's checks, assumes rustc checks
  nothing (overflow and `/ 0` included), and does those checks itself. *Stands
  for `strict`.*

- **L5.** Every operation has a regular form; every operation that can fail also
  has a checked form (L42, L43), which does not nest `Option`/`Result`. *Stands;
  its last clause was superseded by L42.*

- **L6.** Stage 2 removes as many checks as possible, with evidence and closure
  proofs: typekin's checks, and at `strict` also the stand-ins for rustc's.
  *Stands, at `panic_at = anything` (ADR 0028).*

- **L7.** A regular form's body is the level's computation followed by a
  translation to the form's output. The translation is kept separate from
  everything else. *Stands; `compute` and `translate` exist (ADR 0033), the
  helper between them goes with L16.*

- **L8.** The translation: same type on both sides, nothing to translate; `T` to
  `Result<T, ()>`, wrap in `Ok`; `Result<T, ()>` to `T`, panic on `Err`.
  *Superseded by ADR 0028 and L44: a failure panics at `panic_at = anything`;
  below it operators pass the `Result` on and forms with a fixed output are
  omitted.*

- **L9.** Whether a regular form returns an error or panics does not depend on
  what `checked_op()` returns. *Stands; `panic_at` decides it (L44).*

- **L10.** Generated code is rewritten wherever a different shape shares the
  domain with rustc and, through it, LLVM, so that more optimizations apply.
  *Stands.*

- **L11.** No inherent method duplicates a trait impl, with or without a
  different signature: `add()` is dropped, leaving `impl Add` and
  `checked_add()`. *Stands; the tree complies apart from L34's exception.*

- **L12.** A named form without a trait (`pow()`, `ilog2()`) keeps its own value
  type: `Self` for `pow`, `u32` for `ilog2`, `(Self, bool)` for
  `overflowing_add`. It never takes an arbitrary output type: that belongs to
  operators, through `produce` or a type the operator already produces. *Stands;
  its clause "the only change to its output is `Result`" is superseded by ADR
  0028: below `anything` a form that can fail is omitted instead.*

- **L13.** There is no free-form output-type setting. Panicking is not a
  profile: profiles describe numerical behavior, while panicking is runtime and
  language behavior. *Stands; `panic_at` decides it (L44), not L24.*

- **L14.** An off-by-default setting lets typekin emit `unsafe` code where it
  gives faster code (§4.5). *Stands.*

- **L15.** The plan documents where undefined behavior can arise, today and with
  that setting (§4.6). *Stands.*

- **L16.** There are no operation helper functions. Today's private helpers only
  deduplicate a body that several impls share; chaining them never deferred
  validation. Each form carries its own body, shared per right-hand side through
  the `{Op}Rhs` dispatch. *Stands; not done (§2.3).*

- **L17.** Blind trust goes: the `unsafe` friend capability, `with_blind_trust`
  and `_blind_trust`, in every family. *Stands; not done (§3.7).*

- **L18.** It is replaced by a per-friend annotation saying the friend is a
  typekin type with a generated domain. Construction from such a friend is
  validated `Make` that may skip the checks the friend's domain already
  guarantees. *Stands.*

- **L19.** A friend's value is always trusted to lie inside the friend's
  declared domain. Typekin never checks it, even when user `unsafe` code
  produced an invalid value. *Stands.*

- **L20.** A capability implies `Make` only where that makes sense, decided per
  capability, never as a blanket rule. *Stands.*

- **L21.** The key is `enforcement`. `invariant` adds over `lax` that the domain
  invariant is checked in every build, and nothing beyond. *Stands with the
  values `lax`, `invariant` and `strict` (L44).*

- **L22.** The default is `invariant`. Otherwise `a + b` is too painful and no
  one will use the library: a wrapped value must superficially behave as its raw
  value behaves in the language (L27). *Stands.*

- **L23.** Scope of `enforcement`: floats accept every value (rustc's float
  arithmetic never panics, so `strict` acts as `invariant`); bitflag accepts the
  key at the root and forwards it to its nested value type, which rejects its
  own `enforcement`, as with `konst`; text rejects the key until Phase 10
  defines its meanings; packed accepts `enforcement` and `unsafe_code` and
  ignores both, a deliberate exception to AGENTS.md's rule that unsupported
  configuration gets a targeted diagnostic. *Stands.*

- **L24.** Panicking is not configured separately: the `enforcement` value
  implies it. *Superseded by L44: `panic_at` configures it.*

- **L25.** The four values and their table. *Superseded by L44's two tables
  (§1). Of its bullets, "`strict` matches core's `strict_*`, which panic in
  every build" and "checked forms are the same at every value; `produce` stays
  the value conversion; `unsafe_code` stays a separate key" stand. "There is no
  value for typekin's failures as `Result` while rustc's still panic" is
  superseded: `panic_at = arithmetic` and `overflow` are exactly that, and are
  in use.*

- **L26.** The docs stop calling `prove = [...]` a contract and call it a
  checked requirement. *Stands; not done: ADR 0003 (line 47),
  `examples/my_proven.rs` (line 3), README (line 232).*

- **L27.** By default, a wrapped value behaves on the surface as its raw value
  behaves in the language (PHILOSOPHY.md). *Stands.*

- **L28.** A type has two domains: the API domain decides the public API, the
  accepted domain decides validation and optimizations, a subset of the API
  domain and equal to it by default. *Moved to future work, PLAN_9.md §2
  (Q44).*

- **L29.** A proof makes an operation infallible in the API. *Superseded by
  ADR 0028 and L44: no signature depends on a proof. At `panic_at = anything`
  every regular form returns `T`; below it nothing is proven. `prove = [...]`
  stays a checked requirement over the same proofs.*

- **L30.** The API domain is `domain`, and the accepted domain is
  `refine = <domain expression>`, checked as a subset at every pointer width;
  `valid` callbacks belong to `domain`. *Moved to future work, PLAN_9.md §2
  (Q44).*

- **L31.** The error type of fallible regular forms is `()`. *Superseded by ADR
  0035: `error = ()` keeps today's errors (`Raw`, `Option<Raw>`), and
  `error = Name` generates an enum of the same size.*

- **L32.** Every runtime panic has one of two messages, "precondition failed" or
  "postcondition failed", constant and never formatted. *Superseded by ADR
  0035: one literal `{Type}: {subject} {verdict}` per type and kind, never
  formatted and never carrying the value. `strict`'s prechecks use the existing
  `Arithmetic` and `Overflow` rows; the `lax` guard asserts with the literal of
  the check it guards; typekin's internal `typekin … violated` literals stay.*

- **L33.** At `total`, `make` and `map` return `Result`, and `From` conversions
  that can fail are not generated. *Superseded: `make` exists only for
  unvalidated types (`make_auto_of_raw`, `src/integral_items.rs:398-431`),
  `map` is omitted below `anything` (ADR 0028), and typekin generates no `From`
  into a wrapper.*

- **L34.** Inherent methods that shadow a trait method go: the float `min`,
  `max` and `clamp` forwards wherever `Ord` exists. Bitflag's `union`,
  `intersection` and `symmetric_difference` stay as an exception to L11.
  *Stands; the float part is done.*

- **L35.** `_eq` and `_cmp`, with their flags `fn_op_eq` and `fn_op_cmp`, go
  together with the operation helpers (L16). *Stands; not done.*

- **L36.** A friend's `of()` returns `T` at every setting, and at `total`
  accepts only friends proven to fit. *Superseded by ADR 0028 (amended
  2026-11-28): below `anything`, `of` takes `Within` friends only (a primitive
  `Within` source is decided at expansion), and `try_of` takes every `Make`
  friend.*

- **L37.** Under `lax`, a NaN-free float rejects NaN in every build; only the
  rest of its domain is guarded. `Eq`, `Ord` and `Hash` are generated on that
  promise. *Stands.*

- **L38.** A `lax` type publishes no `Within` form and no 8-bit table; its
  constants give `lax` as the reason. Hence these fail to compile: `Within` from
  a `lax` source; the typekin-domain annotation on a `lax` friend; a packed
  window that holds a `lax` field and is narrower than the field's raw type.
  *Stands.*

- **L39.** At `strict`, the `strict_*` forwards become `checked_*` with a
  typekin failure. *Stands; below `anything` they are omitted already.*

- **L40.** `lax`'s debug-only checks are assertions, not failures. At `lax` the
  regular forms keep returning `T`. *Stands.*

- **L41.** A `produce` target that is itself `Option` or `Result` is an ordinary
  value type; with `produce = Some(_) -> Option<Pct>`, `checked_add` returns
  `Option<Option<Pct>>`. *Stands.*

- **L42.** The fallible form of an operation is named and typed as in core:
  `checked_op()` returns `Option<T>`. There is no `try_op`. Today's `checked_*`
  forwards already are these forms and stay. Operations without a core
  counterpart follow the pattern (`checked_bitor`, `checked_not`,
  `checked_wrapping_div`). An operator's checked form exists with the operator,
  no longer with `core_int`. `strict_*` get none. Construction and conversion
  keep std's `try_` convention. *Stands; "at `total`, a fallible `a + b`
  returns `Result<T, ()>`" reads: below `anything`, `Result<T, E>` (ADR 0028,
  ADR 0035).*

- **L43.** Which operations get a checked form: by default every operation that
  can fail before proofs; `with = checked_all` (spelling to confirm) adds one to
  every other operation; never assignment operators or forms that already
  return `Option`, `Result` or a tuple. *Stands.*

From the user, 2026-11-28:

- **L44.** Two keys. `panic_at` stays as ADR 0028 has it and decides which
  failures become `Result`, omitting forms rather than changing signatures.
  `enforcement = lax | invariant | strict` decides who checks and when. The
  2026-11-08 `total` is `panic_at = nothing`; L12's and L33's "`Result` in
  place" are dropped, and checked forms (L42) are the fallible alternative.

Carried over from 2026-11-06, not revisited:

- **D5.** Compile-time checks always run in full.
- **D6.** The `debug_assert!` in `_proven` stays.
- **D7.** `NonZero` storage stays the default.
- **D9.** Proof evidence must be formal.
- Generated code calls no `unsafe`, apart from the opt-in (§4.5).

## 6. Rules (derived)

R1-R11 are proposed (confirm); the user confirmed R12-R14 on 2026-11-28.

- **R1.** Profiles, `enforcement` and `panic_at` are independent (§3.2).
  `sequential`'s overflow check is a typekin check, so `lax` guards it where it
  panics.
- **R2.** Checked forms and every failure reported as `Err` run every check at
  every setting and are never guarded. The same holds for every fallible
  ingress (`try_make`, `try_of`, parsing, Serde, literal macros) and for
  `saturating_next`.
- **R3.** `enforcement` is set once per wrapper, like `konst`, `panic_at`,
  `non_zero` and `precedes`, not per facet: validation is a single function per
  wrapper.
- **R4.** Whether a checked form exists is decided from the configuration,
  before proofs.
- **R5.** `MIN` needs no code of its own (§2.1).
- **R6.** Fix the `sequential` shift truncation at `panic_at = anything` (§2.3).
  *Moved to PLAN_9.md B1.*
- **R7.** Proof policy per (arithmetic, `enforcement`), at
  `panic_at = anything`: `sequential` and `counter` → `Checked`; `int` at
  `strict` → `Checked`; `int` at `lax`/`invariant` → `Wrapping`, which covers
  both builds; wrapping profiles → `Wrapping`. `lax` uses `invariant`'s policy,
  because its validation only runs in debug builds, where `sequential`'s check
  is on as well. Today's `closure_policy` (`src/integral_proof.rs:131-138`) is
  the `invariant` column.
- **R8.** Traits that fix the output to `T` (`*Assign`, `Step::forward`,
  `Step::backward`) exist only where the operation cannot fail or a failure may
  panic. `translate` already does this for assignments; R13 adds `Step`.
- **R9.** `checked_op` returns `Option<T>`, with T the value type, at every
  setting, and typekin never nests it (L42).
- **R10.** Without `unsafe`, the storage type's validity range is the only
  channel that survives calls and memory (§4.4). Typekin's knowledge reaches
  LLVM through the choice of storage.
- **R11.** `unsafe_code = allow` uses `unsafe` only where an invariant holds in
  every build: a validation that has run, or a proof with formal evidence.
  Hence `lax` with it is an error; a domain-aware friend's value outside its
  domain (possible only through user `unsafe`, L19) becomes UB in the target;
  the U forms wait for Phase 5's evidence table.
- **R12.** `lax` beside `panic_at` below `anything` is an error, reported at
  `enforcement`: every validation there is a reported failure (R2), so `lax`
  would guard nothing. *Confirmed.*
- **R13.** `Step` overrides `forward` and `backward` through `compute`. At
  `panic_at = anything`: `int`'s follow the primitive's `Step` (a panic under
  `overflow-checks`, a wrap otherwise), `sequential`'s and `strict`'s panic
  with typekin's message in every build. Below `anything` an overflowing step
  is a reported failure that `Step` cannot return, so `with = range` is an
  error at `panic_at = nothing` (the only level that reports overflow).
  *Confirmed; fixes PLAN_9.md B3 and B4.*
- **R14.** `strict` beside `panic_at = nothing` is accepted and expands as
  `invariant` does: every failure is already checked by typekin and reported.
  *Confirmed.*

## 7. Open questions

Needed before Phase 3 (levels):

- **Q40. Reading a `lax` field of a packed record.** Packed getters re-check the
  stored bits through the field's `try_make` and panic when it fails
  (`"typekin packed field invariant violated"`, `src/packed.rs:986-991`).
  `make` and `with_*` store a `lax` field's value as given, and in release
  builds that value can lie outside its domain. Options:
  - read a `lax` field through an unchecked path whose check `lax` guards, so
    in release the stored value comes back unchanged, like its raw value
    (recommended);
  - keep `try_make`: an out-of-domain value written in a release build panics
    when it is read.

Needed before Phase 4 (checked forms):

- **Q42. Right-hand sides and constness of `checked_op`.** Today's `checked_*`
  forwards take `Self` (or a `u32` amount or exponent) and are stable
  `const fn`s under the default `konst = stable`. An operator dispatches on its
  right-hand side (raw, friends, facet slots) through traits, and calling a
  trait method is `const` only on nightly (`konst = nightly`). One method name
  cannot be both. Options:
  - `checked_op<R>` takes every right-hand side its operator takes, through
    `{Op}Rhs`, and is `const` exactly when its operator is (recommended: every
    right-hand side gets its checked form under core's name, as L5 asks). Stable
    `const` code loses today's `checked_*`;
  - `checked_op` keeps core's signature and stays a stable `const fn`. Raw,
    friend and facet right-hand sides get no checked form, which narrows L5.

Needed before Phase 4b (friends):

- **Q30. Which capabilities imply `Make`.** Confirm the per-capability proposals
  in §3.7's table: `Math` and `Within` keep it, `Bit` gains it, and `Rel`, facet
  friends and the bitflag root do not. One choice is open:
  - `Math` and `Bit` imply `Make` unconditionally (recommended). This matches
    today's `Math`, and the API does not depend on the domain;
  - they imply it only when the target's domain admits the identity (0 for `+`,
    `|` and `^`; 1 for `*`; all ones for `&`), decided at expansion. This is
    exact, but the API then changes with the domain: `Math` on `2..=100` would
    lose `Make`.

- **Q31. How the target skips checks.** Options:
  - per check (recommended):
    - the target's validation splits into its top-level conjuncts: domain atoms
      and each callback (`Validation`, `src/zz_lib.rs:878-955`);
    - for each conjunct, rustc computes a constant from the friend's published
      form, using the `Within` subset check, that says whether the friend's
      domain implies it;
    - each conjunct is emitted as `IMPLIED || check(raw)`, which rustc folds;
    - the 8-bit table gives exact per-conjunct answers for `u8`/`i8` friends;
    - Phase 5 then needs evidence for the subset check and the forms too;
  - storage only: no typekin analysis. LLVM folds what the friend's storage
    tells it (§4.4), and under the opt-in, what U1 tells it;
  - all or nothing: skip validation when `Within` would succeed, otherwise
    validate fully.

- **Q32. Spelling of the annotation.** Options:
  - a marker on the friend declaration, outside the capability list, such as
    `friend = typekin _(Percent) -> Math` (recommended: it describes the friend,
    not what the friend may do);
  - a capability, such as `_(Percent) -> [Math, Domain]`.

  Also: reject the annotation on primitive friends, whose domain is the whole
  type (recommended), or accept it as a no-op.

- **Q33. `Within` and the annotation.** Options:
  - `Within` becomes the annotation plus the requirement that nothing is left to
    check, and it fails to compile otherwise, as today (recommended);
  - drop `Within`. Domain-aware construction with nothing left to check covers
    its runtime behavior, but the compile-time guarantee goes, and with it `of`
    below `panic_at = anything` (ADR 0028).

Needed before Phases 5-10:

- **Q10. Evidence method.** Options:
  - Kani on the real hull and `settle` code, per width, with one or two symbolic
    intervals, plus a written lemma lifting it to n intervals; SMT or a written
    proof where Kani cannot finish (likely 128-bit `*`, `/`, `%`). Recommended;
    it starts with a spike.
  - SMT only (z3/cvc5): symbolic bounds over the integers, bit-vectors per width
    for `& | ^`.
  - Written proofs only.

- **Q11. Budget.** Options:
  - default ≤ 8 intervals, `with = proven` up to a hard cap of 16 (recommended;
    at worst about 3× the expansion without proofs);
  - lift the cap on opt-in (about 16× the cost at 64 intervals).

- **Q12. README.** May Phase 9 edit README.md? Four changes are involved:
  - "The Catch" (`README.md:191-250`): its `cfg(not(debug_assertions))`
    validator recipe becomes `enforcement = lax`, and its proof default changes;
  - the two tables of §1;
  - `prove` no longer called a contract (`README.md:232`, L26);
  - the blind-trust (`unsafe` friend) material.

- **Q13. `invariant` with no overflow proven.** Options:
  - keep `lhs + rhs` (recommended; L2 leaves rustc's checks to rustc);
  - emit `wrapping_add`, which drops rustc's dead check in debug builds.

- **Q21. Enum storage.** Options:
  - default when the hull has at most 256 values at every width and the domain
    is not the whole type (recommended):
    - `without = enum_storage` turns it off, and `with = enum_storage` raises
      the limit to 4 096;
    - every validated `u8`/`i8` qualifies;
    - it costs about 7 ms of compile time per type at 256 values;
  - opt-in only;
  - none.

  With any enum storage, confirm the §4.4 rules: one storage type per wrapper,
  with the precedence enum, `NonZero`, niche (ADR 0034), `Wrapping`; the same
  hull at every pointer width, or no enum storage; the enum derives only `Clone`
  and `Copy`, and traits go through `raw()`; and `Option<Wrapper>` may shrink.

- **Q23. Narrower primitive field.** It changes `size_of`, which is API.
  Options:
  - not now (recommended): an enum with `#[repr(raw)]` gives the exact hull
    without changing the size;
  - an opt-in flag.

- **Q26. Spelling of the `unsafe` opt-in.** Options:
  - a root key `unsafe_code = allow | deny`, default `deny` (recommended). It
    mirrors rustc's `unsafe_code` lint and stays out of profiles;
  - a `with = unsafe_code` flag, which profile bodies would also accept.

- **Q27. Which `unsafe` forms.** Recommendation:
  - U1–U5 for integers;
  - U6 later, since it rests on an incomplete internal feature;
  - floats reject the key with a targeted diagnostic until a float form shows a
    measured gain;
  - `packed` accepts the key as a no-op (L23).

  Also confirm §4.5's rule that each U form gets a `debug_assert!` of its fact,
  and R11's consequences (`lax` with the opt-in is an error).

- **Q28. `#![forbid(unsafe_code)]` in the consumer.** [INFERENCE] rustc
  suppresses most lints inside external macro expansions, so `unsafe` carrying
  typekin's own spans may not trigger the consumer's `unsafe_code` lint.
  Options:
  - give every generated `unsafe` the span of the user's `unsafe_code = allow`
    token, so the consumer's lint level applies, and verify it with a fixture
    crate (recommended);
  - leave it as is; the opt-in key is then the only record.

- **Q34. ADR layout (§12).** Five new ADRs (0036-0040, one per topic); proof
  evidence and the budget extend ADR 0003. The alternative is one ADR for the
  whole plan.

Settled since 2026-11-08:

- **Q22** (`NonZero` holding `raw ^ k`): ADR 0034 generalizes it to opt-in niche
  storage for every domain that excludes a value.
- **Q37** (narrowing that breaks an infallible operation) and **Q39** (releases
  that prove more): no signature depends on a proof (L29, L44), so narrowing or
  a new proof rule changes only whether validation runs.
- **Q44** (keep `refine`): moved to future work with Q38, PLAN_9.md §2
  (2026-11-28).

## 8. Measurements (2026-11-06, not re-measured since ADR 0033)

Measured on an i9-12900K at opt-level 0, Cargo's default for proc macros. "Proof
cost" is the whole-expansion time with `with = [proven]` minus
`without = [proven]`.

Value count makes no difference:

| Domain                                   | Proof cost |
|------------------------------------------|------------|
| `u32` `1..34` (33 values)                | 0.60 ms    |
| `u32` `1..=4_000_000_000`                | 0.74 ms    |
| `u128` `1..34`, 84 closure questions     | 0.46 ms    |
| `u128` `1..=2^127`, 84 closure questions | 0.45 ms    |

Interval count drives cost, roughly quadratically:

| Intervals | Proofs, `u64` | Proofs, `isize` | Expansion without proofs | Proofs ÷ expansion |
|-----------|---------------|-----------------|--------------------------|--------------------|
| 1         | 0.95 ms       | 0.74 ms         | 5.9 ms                   | 16%                |
| 2         | 1.1 ms        | 1.2 ms          | 6.1 ms                   | 20%                |
| 4         | 2.0 ms        | 2.3 ms          | 6.4 ms                   | 36%                |
| 8         | 5.4 ms        | 6.1 ms          | 6.9 ms                   | 88%                |
| 16        | 16.6 ms       | 22.4 ms         | 8.1 ms                   | 277%               |

Reproduction (throwaway; debug test profile):

- **Per question:** parse a `Domain`, call `resolve(subject, false)`, then time
  `ResolvedDomain::closure(op, rhs, policy)` over 84 questions for 20 rounds.
- **Per type:** time `integral::ekran_with` with and without `proven`, as the
  helpers in `src/unit/t_proof.rs` (`expansion_of`, `proven_expansion_of`) do.
- **Domains:** pieces spaced 1 000 apart, with every other piece negated for
  signed types.
- **rustc classes:** the §2.1 probe.

## 9. Changes

### 9.1 Since 2026-11-08 (this rework)

- **Two keys (L44).** `enforcement = lax | invariant | strict` beside
  `panic_at`; `total` is `panic_at = nothing`. L8, L24, L25 (table) and the
  "`Result` in place" clauses of L12 and L33 are superseded; R8 now reads
  through `translate`; R12-R14 are new, confirmed on 2026-11-28.
- **Shipped meanwhile:** the operation model (ADR 0033: `compute`, `translate`,
  slots, rows, `StoragePlan`), so "one emitter" (L7) and the code-map entries
  of the old §11 point at it; `panic_at` (ADR 0028), which already reports
  arithmetic failures through `checked()` and `_or_err`; literal messages and
  `error = Name` (ADR 0035), which supersede L31 and L32 and the future work
  on panic messages and an error enum; `counter` and `limit` profiles; float
  `min`/`max`/`clamp` gated on `Ord` (half of L34).
- **No signature depends on a proof** (L29 superseded): Q37 and Q39 are
  settled, and the second domain lost its main reason: `refine` (L28, L30, Q38)
  moved to PLAN_9.md §2 (Q44).
- **L33 and L36 superseded** by what exists: `make` only for unvalidated types,
  no `From` into a wrapper, `of`/`try_of` per ADR 0028.
- **Storage:** ADR 0034's niche storage joins §4.4's encodings and precedence;
  Q22 is settled.
- **Findings:** four bugs (shift truncation, `fn_math_*`, two in `Step`),
  collected in PLAN_9.md §1; `_eq`/`_cmp` are dead code (L35).
- **ADR numbers:** 0028 and 0033 are taken (`panic_at`, operation model), so
  the new ADRs are 0036 onward (§12).

### 9.2 From the 2026-11-06 plan to 2026-11-08

- Levels `typekin | core | none` became `enforcement`. `none` (wrapping
  everywhere) was dropped: wrapping is what a profile means, not a check level.
- D2 (no cfg guards) is overturned by `lax`. D12 (no debug-only shortcut) still
  holds for `invariant` and `strict`.
- D8 (proofs never remove rustc's checks) is overturned for `strict`.
- D1 (a value is always valid) holds at `invariant` and `strict`. `lax` relaxes
  it in release builds.
- D4 (ingress is always validated) now covers only fallible ingress under `lax`.
- A2 (profiles as presets; contradicting them is an error) is dropped.
- A1 (operators that cannot return a failure panic with typekin's panic) holds
  at `panic_at = anything`.
- AGENTS.md's "generated code calls no `unsafe` code" gains an opt-in exception
  (§4.5). ADR 0003's claim that a wrong proof reaches `new_unchecked` is stale
  (§4.6).
- Blind trust (the `unsafe` friend capability, `with_blind_trust`,
  `_blind_trust`) goes (L17). AGENTS.md's blind-trust rules go with it, and its
  naming rule ("`blind_trust`, never `trusted`") needs another example.
- ADR 0022 rejected fallible operators ("It will be an unpleasant API"). ADR
  0028 reversed that below `panic_at = anything`.
- Corrections to the old plan: under the wrapping profiles, `MIN / -1` never
  panicked; they emit `wrapping_div`. Integers have no `Sum`/`Product`.

## 10. Phases

Tests follow AGENTS.md: consumer-visible behavior in `src/e2e` (`fx_*`/`test_*`
inline modules; slow modules under `#[cfg(feature = "default")]`), diagnostics
in `src/unit`, assembly in the `asm_case_*` fixture crates. Every phase ends by
updating the ADRs it implements (§12): status, consequences and code
references. PLAN_2.md lists, per item, where each change lands in the operation
model.

### Phase 0: align and record

1. Answers to §7.
2. Record the decisions before any code changes (§12):
    - write the new ADRs, with status "Accepted (not implemented)". ADR 0036
      contains the two tables of §1 verbatim;
    - update each affected existing ADR: ADR 0028 gains `enforcement` beside
      it (L44, R12-R14); ADR 0003 stops calling `prove` a contract (L26) and
      loses the stale `new_unchecked` claim (§4.6, PLAN_9.md B5); mark the
      decisions this plan replaces and point to the new ADR.

### Phase 1: parse and resolve

1. Add a `Key` row and an `Enforcement` enum with one name table (`Named`,
   `parse_choice`), and a `WrapperWide` field and `parse_attr` arm (PLAN_2.md
   W1-W3).
2. `REJECTIONS` rows, reported at the key: the nested bitflag value type rejects
   its own `enforcement` (`embed` forwards the root's, L23); facets reject it
   (R3); text rejects it until Phase 10. Packed accepts it as a no-op (L23),
   with a test that packed output is unchanged with every value.
3. `WrapperWide::validate()`: R12 (`lax` below `panic_at = anything`); later
   R11 (`lax` with `unsafe_code`). Floats accept every value; `strict` acts as
   `invariant` (L23).
4. Thread the value into `Cfg` beside `panic_at`, as an input of
   `Maker::compute` and of the `Check` that construction receives.
5. Tests (`src/unit`): every diagnostic.

### Phase 2: the regular forms (at `invariant`)

1. Write each body of an operator, `Neg`, `Not` and shift from `compute` into
   its form (PLAN_2.md W6):
    - binary operators get one body per right-hand side, in its `{Op}Rhs` impl;
      `Add<T>` and `AddAssign<T>` forward to it, for wrappers with and without
      facets;
    - `Neg`, `Not` and raw shift amounts carry the body in their own impl.
2. Remove the private helpers (`validating_helper`, `make_fn_math_binary`,
   `make_fn_math_helpers`, `make_fn_math_unary`, `helper_name`,
   `has_wrapping_helper`, `_{helper}_proven`) and the `fn_math_*` flags (L16),
   and `_eq` and `_cmp` with `fn_op_eq` and `fn_op_cmp` (L35).
3. R13: `Step::forward`/`backward` through `compute` (`int` follows the
   primitive, `sequential` panics with typekin's `Overflow` message), and
   `with = range` beside `panic_at = nothing` is an error (PLAN_9.md B3, B4).
4. Tests:
    - per right-hand side and facet slot: values and panics unchanged;
    - `Step::forward` on `int` wraps in a release build and panics with
      overflow checks (fixture crate), on `sequential` panics with typekin's
      message;
    - `with = range` beside `panic_at = nothing` (`src/unit` diagnostic);
    - the removed flags are unknown (`src/unit` diagnostic);
    - the existing e2e tests keep their `a + b`;
    - assembly: today's output unchanged for every existing case.

### Phase 3: `lax` and `strict` in the computation

1. `lax`: guard validation and `sequential`'s check with
   `cfg!(debug_assertions)`, as assertions that leave the regular forms' types
   alone (L40), through a `Check` (PLAN_2.md W10). Leave every path §3.5 lists
   as never guarded alone, including a NaN-free float's NaN rejection (L37).
   `lax` types publish `lax` as the reason for having no form and no table
   (L38, `make_within_source`). Packed getters of `lax` fields per Q40.
2. `strict`: the §3.4 forms for every class that still panics at the
   wrapper's `panic_at` (operators, shifts, `Neg`, `core_int` forwards,
   `Step`), from data in the `OpSpec` and `CoreFwd` rows (PLAN_2.md W5, W7).
3. Proof policy per R7 (`closure_policy`), from the `ProfileSpec` row and the
   value (PLAN_2.md W4).
4. Tests:
    - e2e per `enforcement` × `panic_at`: overflow, `/ 0`, `MIN / -1`,
      `MIN % -1`, shifts and `ilog`; `lax` panics on an invalid result
      in-crate (tests build with debug assertions), and the assembly row below
      shows its release behavior;
    - at `lax`, the regular forms return `T` (typed bindings, L40);
    - `strict_*` panics with typekin's message at `strict` (L39);
    - fixture crate, rejections (L38): `Within` from a `lax` source, and a
      packed window narrower than a `lax` field's raw type;
    - `strict` beside `panic_at = nothing` expands as `invariant` (R14);
    - assembly: `invariant` unchanged; `strict` equal to hand-written
      `checked_*` plus a panic; `lax` at opt-level ≥ 1 without debug
      assertions equal to the raw operation, and for a NaN-free float equal to
      the raw operation plus the NaN check (L37).

### Phase 4: checked forms

1. Move the checked forms into the `{Op}Rhs` dispatch (§3.3), per Q42. Today's
   `checked_*` forwards (`CORE_INT`, `src/zz_forward.rs:350-536`) become the
   checked forms of their operations (L42), and `CoreFwd` gains its `forms`
   column (PLAN_2.md W7).
2. Apply R9, L41 and L43, with the `checked_all` flag. Each form is a `Forward`,
   removable with `without = fn_checked_*` (PLAN_2.md W11). Constness follows
   the operator's `konst_*` flags.
3. Tests:
    - a checked form returns `None` on failure at every setting and never
      panics;
    - below `anything`, a fallible `+` returns `Result<T, E>`, and
      `checked_add` returns `Option<T>` (typed bindings);
    - an operator's checked form exists under `without = core_int`;
    - a `produce` target that is itself `Option` comes back nested (L41);
    - with `checked_all`, an infallible operation has a checked form, always
      `Some`; without it, the form is absent (`assert_no_method!`);
    - ownership of non-`Copy` friends;
    - absence after removal (`assert_no_method!`).

### Phase 4b: friends with a typekin domain (Q30-Q33)

Removing blind trust can land at any time after Phase 0. The annotation needs
Q31's design.

1. Remove blind trust (L17) in every family, with its example, fixtures and
   tests (§3.7), the `Within`-beside-`unsafe` diagnostic and
   `settle_panic_at`'s rejection of it.
2. Apply Q30: `Bit` implies `Make`, and the rest of §3.7's table stays as is.
3. Parse the annotation (Q32). Reject it with a targeted diagnostic on primitive
   friends, whose domain is the whole type.
4. Emit domain-aware construction per Q31, on top of `src/integral_within.rs`
   and `src/zz_domain_within*.rs` (PLAN_2.md W10); `Within` per Q33.
5. Tests:
    - e2e: a friend with domain `1..4` into a target `1..10 & !{3}` rejects `3`.
      A friend value outside its domain, built with `transmute` over plain
      storage, passes through unchecked (L19);
    - fixture crate: the annotation on a non-typekin friend fails to compile;
    - unit: the diagnostics;
    - assembly: the skipped checks are absent, and validation stays without the
      annotation (the negative control).

### Phase 5: formal evidence (Q10)

1. A spike: install the chosen tools and time `+` at `u64` and `*` at `u128`.
2. One lemma per rule:
    - the hull rules: corners for `+ - * /`, `div_euclid` and `midpoint`; `%`
      and `rem_euclid`; `& | ^`; shifts; `neg`, `!`, `abs`, `isqrt`;
    - `settle` per policy, `MIN / -1` included;
    - `split` and `merge`;
    - the new obligations of §4.1;
    - the `Within` subset check and the published forms
      (`src/zz_domain_within*.rs`), if Q31 relies on them.
3. Record which `ClosureOp` × `Policy` × `Rhs` combinations have evidence. Only
   those may return `Closure::Proven`; the rest return "not proven".
4. Keep the exhaustive 8-bit sweeps (`src/unit/t_domain_closure.rs`) as
   regression tests.

### Phase 6: proofs remove checks

1. Add queries on `ResolvedDomain` for the §4.1 obligations (PLAN_2.md W12).
2. `settle_proven` (`src/integral_cfg.rs:1017-1052`): the §4.3 budget defaults,
   per Q11.
3. Tests:
    - expansion tokens in `src/unit/t_proof.rs` for a wide type within budget;
    - the budget boundary (8 against 9 intervals);
    - assembly: a proven `strict` operation equal to the bare `wrapping_*`, and
      an unsigned `NonZero` divisor without a zero test.

### Phase 7: storage that tells LLVM the domain (Q21, Q23)

1. Choose the storage per §4.4 beside `NonZero`, niche storage (ADR 0034) and
   `Wrapping` (`requires_non_zero_storage`, `src/integral_cfg.rs:368-374`).
2. Emit it as `Base::Enum` in `StoragePlan` (`src/integral.rs:770-905`;
   PLAN_2.md W10, W12, D0.5):
    - the enum declaration, after the item as the ordering rule requires, inside
      the `hide_in` module;
    - safe `match` construction and `as` reads, both valid in `const`.
3. Tests:
    - e2e:
        - `size_of` unchanged, and the `Option<W>` niche;
        - construction and rejection at the hull's edges and at holes;
        - a value outside the hull panics on every construction path;
        - generic wrappers;
        - bitflag value types keep primitive storage without the opt-in;
    - unit: `AsRef<raw>` rejected with enum storage;
    - assembly:
        - validation of `Pct / Pct` folds with enum storage, and stays with
          `without = enum_storage` (the negative control);
        - `x / divisor` without a zero test;
        - a user-side array index without a bounds check;
    - compile-time measurements at the Q21 limits.

### Phase 8: opt-in `unsafe` (Q26-Q28)

This needs Phase 5's evidence table: U2–U4 apply only to proofs with evidence.

1. Parse the key (Q26) at the root, as a `WrapperWide` field (PLAN_2.md W1-W3).
   Reject it with `lax` (R11) and per Q27; packed accepts it as a no-op (L23),
   with a test that its output is unchanged.
2. Emit U1–U5 through the existing emitters, with spans per Q28: raw reads
   (`StoragePlan::extract`); storage construction (`storage_expression`);
   `_proven` and `_within`; the proven forms of §4.1.
3. Tests:
    - e2e: every result unchanged for valid values (the existing suites, run
      with the opt-in);
    - unit: the `lax` and float rejections;
    - fixture crate: `#![forbid(unsafe_code)]` with the opt-in fails to compile
      (Q28);
    - assembly: each U form equal to hand-written `unsafe` code, and the opt-in
      never larger than the safe output; without the opt-in the checks stay (the
      negative control);
    - Miri over the opt-in modules, as their own feature-gated module set
      (AGENTS.md: a missing Miri fails the run, never skips).

### Phase 9: documentation

- `src/lib.rs` and AGENTS.md: `enforcement` beside `panic_at`, profiles,
  operators, friendship, storage, the packed no-op exception, the `unsafe`
  opt-in, constness and the proof default;
- AGENTS.md: the blind-trust rules go; its naming rule, which says "checked" is
  not used for typekin validation: `checked_op` is now the fallible form of
  every operation, as in core, and validates its result (L42); the naming
  rule's blind-trust example needs another;
- the two tables of §1, verbatim, in `src/lib.rs` and in README per Q12;
- `prove` no longer called a contract (L26): README per Q12,
  `examples/my_proven.rs` and its expansion;
- a final pass over the ADRs of §12;
- examples with their `_exp.rs` (`just <name>-expand`, then
  `cargo +nightly fmt`): `my_blind_trust` removed, `my_panic_at` showing
  `enforcement` beside it;
- PHILOSOPHY.md's blind-trust passage (around line 106).

### Phase 10: text (L23)

Text accepts `enforcement` from this phase on, with meanings defined here: `lax`
guards panicking ingress, `strict` adds char-boundary and index prechecks to the
regular string operations, and some values may end up behaving alike. Text
friends with a typekin text domain (§3.7).

## 11. Code map (2026-11-28)

- Computation and translation: `Maker::compute`, `OpRef`, `Body`
  (`src/integral_compute.rs:39-173`); `panicking`, `reported`, `checked`,
  `method_rhs` (`:251-377`); `translate`, `Translation`, `PanicAt`
  (`src/integral_cfg.rs:120-206`); `settle_panic_at` (`:1177-1229`).
- Operator emission: `make_operator`, `make_form`, `binary_op`, `make_op_impl`,
  `make_math_unary` (`src/integral_impls.rs:619-897`); helpers
  (`src/integral_items.rs:80-215`, `:774-794`; `src/integral.rs:1429-1460`);
  `_eq`/`_cmp` (`src/integral_items.rs:982-1053`).
- `{Op}Rhs`: `make_rhs_traits` … `facet_assign_impl`
  (`src/integral_friend.rs:452-671`); `IntegralName::RhsTrait`
  (`src/integral_cfg.rs:1751`, `:1821-1823`).
- Slots and profiles: `RhsKind`, `Slot`, `Slots`, `PROFILES`, `Arithmetic`
  (`src/zz_profile_integral.rs:51-675`); `resolve_facets`, `settle_slots`
  (`src/integral_cfg.rs:604-728`).
- Rows: `OpSpec`/`OPS` (`src/zz_values.rs`), `IntegralFlag::of_op`
  (`src/integral_cfg.rs:1699-1736`); `CoreFwd`, `Panics`, `CORE_INT`
  (`src/zz_forward.rs:17-536`); forward emission (`src/integral_forward.rs`).
- Construction: `_or_panic`, `_or_err`, `_proven`, `try_make`, `map`, `of`,
  `try_of` (`src/integral_items.rs:302-539`, `:1057-1213`); `Validation`,
  `Check`, `OnInvalid` (`src/zz_lib.rs:878-966`); `Messages`, `Failure`
  (`:605-782`); `error = Name` (`src/integral_error.rs`).
- Storage: `StoragePlan`, `Base`, `storage_expression`, `extract`
  (`src/integral.rs:770-905`); `requires_non_zero_storage`
  (`src/integral_cfg.rs:368-374`); `settle_as_ref` (`:1003-1015`).
- Proofs: `closure_policy`, `operator_proof`, `proofs_available`
  (`src/integral_proof.rs:48-187`); `prove` (`:206-465`); `settle_proven`
  (`src/integral_cfg.rs:1017-1052`); closure analysis
  (`src/zz_domain_closure.rs`: `MAX_INTERVALS` :32, `Policy` :59,
  `ResolvedDomain::closure` :314, `intervals` :374, `settle` :673, hull rules
  :851-1015).
- `Step`: `make_range`, `step_direction` (`src/integral_impls.rs:133-221`).
- `Within`: `src/integral_within.rs` (sources :83-212, `_within` :381-411,
  proofs :465-653); `Opaque` (`src/zz_domain_within.rs:86-160`); subset check
  (`src/zz_domain_within_const.rs`).
- Friends: `Capability`, per-site tables, protocol emission
  (`src/zz_friend.rs`); integral protocol (`src/integral_friend.rs:716-895`).
- Keys: `Key`, `Site`, `REJECTIONS` (`src/zz_lib.rs:1587-1755`); `WrapperWide`,
  `embed` (`src/integral_cfg.rs:209-262`).
- Packed getters: `src/packed.rs:911-1001`.
- bitflag nested profile: `src/bitflag.rs:2244-2275`; enum shifts `:1722-1750`.
- Literal macros: `src/zz_lit.rs:347-418`.

## 12. ADRs

Phase 0 records every decision of this plan in ADRs before any code changes, and
each later phase updates the ADRs it implements. ADRs 0029-0032 were reserved
for this plan on 2026-11-08 and are left unused; 0028 and 0033 went to
`panic_at` and the operation model.

### 12.1 New ADRs

| ADR                              | Covers                                                                                                                                                                                                                                                                                                                                  |
|----------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `adr0036__enforcement.md`        | the `enforcement` key beside `panic_at`: values, the two tables of §1 verbatim, default and scope (L1-L4, L21-L23, L27, L44); rustc's check classes and `MIN` (§2.1); levels against profiles and `panic_at` (R1, R12, R14, §3.2); `strict` prechecks, `strict_*` included (§3.4, L39); `lax` guards as assertions, what stays unguarded, and why `lax` types publish no domain (§3.5, L37, L38, L40); proof policy (R7). Q13, Q40 |
| `adr0037__operation_forms.md`    | regular and checked forms, the translation, `Step` (R13), no inherent duplicates, no operation helpers (L5, L7, L9, L11-L13, L16, L34, L35, L41-L43, R2, R4, R8, R9, §3.3, §3.6). Q42                                                                                                                                                  |
| `adr0038__domain_storage.md`     | storage that tells rustc and LLVM the domain, beside ADR 0034's niche storage (L10, R10, §4.4). Q21, Q23                                                                                                                                                                                                                                |
| `adr0039__unsafe_opt_in.md`      | `unsafe_code = allow`, and where UB can arise (L14, L15, R11, §4.5, §4.6). Q26-Q28                                                                                                                                                                                                                                                      |
| `adr0040__typekin_friends.md`    | blind trust removed; friends with a typekin domain, domain-aware construction and trust; which capabilities imply `Make`, and why (L17-L20, §3.7). Q30-Q33                                                                                                                                                                              |

Proof evidence and the budget extend ADR 0003 instead of getting their own ADR.

### 12.2 Updated ADRs

| ADR                              | Update                                                                                                                                                                                                                                                       |
|----------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| 0003 closure proofs              | the `proven` default by interval budget at every width (§4.3, Q11); formal evidence (D9, Q10) and its table; `prove` is a checked requirement, no longer "a checked contract" (L26); the new obligations (§4.1); policy per `enforcement` (R7); the stale `new_unchecked` claim (§4.6) |
| 0004 float semantics             | `enforcement` on floats (`strict` acts as `invariant`, L23); a NaN-free float rejects NaN in every build, even at `lax` (L37); floats reject `unsafe_code` (Q27)                                                                                              |
| 0005 `hide_in`                   | `blind_trust_visibility` goes with blind trust (L17)                                                                                                                                                                                                         |
| 0007 generated trait impls       | `Step` overrides `forward`/`backward` (R13); operator impls forward to `{Op}Rhs` for every wrapper                                                                                                                                                           |
| 0008 friendship model            | friend right-hand sides through `{Op}Rhs` for every wrapper; the `unsafe` capability goes, replaced by friends with a typekin domain (§3.7); `Bit` implies `Make` (L20, Q30)                                                                                 |
| 0009 bitflag model               | `enforcement` and `unsafe_code` forwarded to the nested value type (L23); the set methods stay as stable `const fn`s (L34); nested `unsafe` friends and `with_blind_trust` go (L17); enum storage opt-in (D0.5)                                               |
| 0010 facets                      | every wrapper dispatches through `{Op}Rhs`; `enforcement` and `unsafe_code` are wrapper-wide (R3)                                                                                                                                                            |
| 0011 profiles and storage        | profiles describe numbers only (L13, R1); storage precedence: enum, `NonZero`, niche, `Wrapping` (§4.4)                                                                                                                                                      |
| 0012 sequence numbers            | `sequential`'s and `counter`'s overflow under `enforcement` (§3.2)                                                                                                                                                                                           |
| 0013 pointer widths              | enum storage needs the same hull at every width (§4.4)                                                                                                                                                                                                       |
| 0014 `friends` and `constructor` | the `unsafe` capability and its `Unsafe` protocol trait go (L17)                                                                                                                                                                                             |
| 0015 constness                   | whether checked forms stay stable `const` (Q42); `helper_konst` no longer covers operation helpers (L16)                                                                                                                                                     |
| 0016 codegen architecture        | the helper layer goes (L16)                                                                                                                                                                                                                                  |
| 0018 removals and opt-outs       | the `fn_math_*` flags are removed (L16), and `fn_op_eq`/`fn_op_cmp` (L35); removal of checked forms (`fn_checked_*`); the `checked_all` flag (L43)                                                                                                            |
| 0019 assembly verification       | comparisons for `enforcement`, enum storage and the `unsafe` forms                                                                                                                                                                                           |
| 0020 test architecture           | the Miri module set (Phase 8)                                                                                                                                                                                                                                |
| 0022 integral API surface        | checked forms for every fallible operation, merged with the `checked_*` forwards (L42); no inherent duplicates (L11, L34); `unsafe` core methods are still never forwarded, even where typekin uses them internally under the opt-in                         |
| 0023 packed                      | packed accepts `enforcement` and `unsafe_code` as no-ops (L23); a window holding a `lax` field is as wide as its raw type (L38); reading a `lax` field back (Q40)                                                                                             |
| 0024 `Within`                    | `lax` sources publish no form or table (L38); DW3 ("a proof bug cannot become UB") holds only without the `unsafe` opt-in; `Within` and the friend annotation (Q33); its forms also serve domain-aware construction (Q31)                                    |
| 0028 `panic_at`                  | `enforcement` beside it (L44); `lax` below `anything` is an error (R12); `strict` at `nothing` (R14); `range` at `nothing` (R13)                                                                                                                              |
| 0033 operation model             | "Left for `PLAN_1.md`" resolved item by item as the phases land                                                                                                                                                                                              |
| 0034 niche storage               | its place in the storage precedence beside enum storage (§4.4)                                                                                                                                                                                               |
| 0035 failure messages            | `strict`'s prechecks and the `lax` guard reuse the existing `Failure` rows (L32)                                                                                                                                                                             |

ADR 0021 (text) loses blind trust now (L17) and gains `enforcement` and text
friends with Phase 10. ADR 0025 (Serde) is unchanged: deserialization already
returns its failure.

## 13. Future work

Not part of this plan. Recorded so that the decisions above leave room for it.

- **`refine` (L28, L30)**: moved to PLAN_9.md §2.
- **Serde messages.** Serde still reports `"invalid value"`; ADR 0035 leaves
  its move to `Messages` to a later plan.
- **Friends' domains below `anything`.** How `of` could learn and check the
  domain of a friend that is neither a typekin type nor a primitive, so that
  such a friend keeps `of` below `panic_at = anything` too.
