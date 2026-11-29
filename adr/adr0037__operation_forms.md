# ADR 0037: Operation forms: regular and checked

- Status: Accepted (implemented, `master@23254e2:PLAN_1.md` Phases 2 and 4)
- Date: 2026-11-28
- Related: `master@23254e2:PLAN_1.md` §3.3, §3.6, §5 (L5, L7, L9, L11-L13, L16,
  L34, L35, L41-L43), §6 (R2, R4, R8, R9, R13), §7 (Q42);
  `master@23254e2:PLAN_9.md` B2-B4; `src/integral_compute.rs`
  (`Maker::compute`), `src/integral_cfg.rs` (`translate`),
  `src/integral_friend.rs` (`make_rhs_traits`, `facet_rhs_impl`),
  `src/integral_impls.rs` (`make_op_impl`, `make_math_unary`, `make_range`,
  `step_direction`), `src/integral_items.rs` (operation helpers, `_eq`, `_cmp`),
  `src/zz_forward.rs` (`CORE_INT`), `src/zz_conv.rs` (`OperatorOutput`); ADR
  0007, ADR 0010, ADR 0015, ADR 0018, ADR 0022, ADR 0028, ADR 0033, ADR 0035,
  ADR 0036

## Context

Today every operation goes through `Maker::compute` and `translate` (ADR 0033),
but private helpers (`_add`, `_neg`, `_{op}_wrapping`, `_{op}_proven`) still sit
between them for every slot except facet `{Op}Rhs` impls. Checked forms exist
only as `core_int` forwards (`checked_add` on `Self`), off by default under most
profiles. `Step` overrides the checked and overflowing methods but not
`forward`/`backward`, so core's always-panicking default applies
(`master@23254e2:PLAN_9.md` B3, B4). The `fn_math_*` flags can remove a helper
that an operator still calls (B2). `_eq` and `_cmp` are emitted and never
called.

## Decision

- **Two forms per right-hand-side kind** (same type, raw amount, friend, facet
  slot), both starting from the computation, which gives `T` or a failure:

  | Form           | Returns                                                                                | Behavior                                                                                                                       |
  |----------------|----------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------|
  | Regular form   | `T` at `panic_at = anything`; below it `Result<T, E>` for operators, or omitted        | The trait impl (`impl Add`) where a trait exists, the named method (`pow()`) otherwise: the computation, then the translation. |
  | `checked_op()` | `Option<T>`                                                                            | Checks every precondition first and validates, at every setting, and never panics (R2). Named as in core (L42).                |

  T is the form's value type: `Self`, a type the operator already produces, or
  the `produce` target for operators; a named form keeps its own (`Self` for
  `pow`, `u32` for `ilog2`, `(Self, bool)` for `overflowing_add`, L12). E is
  `Option<Raw>`, or the generated error under `error = Name` (ADR 0035).

- **Can fail** means the computation still contains a typekin check that reports
  failure (`Body::fails`). Checks left to rustc and `lax`'s guarded checks do
  not count (L40).

- **One regular form (L11).** Where a trait exists, the trait impl is the
  regular form; no inherent method duplicates it, whatever its signature (no
  `add()` beside `impl Add`), since method-call syntax prefers inherent methods.
  Exception: bitflag's `union`, `intersection` and `symmetric_difference` stay
  (L34). The float `min`/`max`/`clamp` part of L34 is done.

- **Checked forms (L42, L43).** `checked_op()` returns `Option<T>` at every
  setting and is never nested (R9); there is no `try_op`. A `produce` target
  that is itself `Option` or `Result` is an ordinary value type and comes back
  nested (L41). Today's `checked_*` forwards are these forms and stay.
  Operations without a core counterpart follow the pattern (`checked_bitor`,
  `checked_not`, `checked_wrapping_div`). An operator's checked form exists with
  the operator, no longer with `core_int`. By default every operation that can
  fail before proofs has one; `with = checked_all` adds one to every other
  operation; never assignment operators, forms that already return `Option`,
  `Result` or a tuple, or `strict_*`. Construction and conversion keep std's
  `try_` convention. Whether a checked form exists is decided from the
  configuration, before proofs (R4), so no proof or domain edit adds or removes
  a method.

- **Dispatch (Q42, answered 2026-11-28).** `checked_op<R>` takes every
  right-hand side its operator takes, through the `{Op}Rhs` traits facets
  already generate, and is `const` exactly when the operator is. Each right-hand
  side's `{Op}Rhs` impl holds the body of the regular form and of `checked_op`;
  `Add<T>` and `AddAssign<T>` forward to it. Wrappers without facets go through
  the same machinery. Unary operators and raw shift amounts keep their own trait
  impl with the body inline.

- **The translation (L7, L9)** is today's
  `translate(fails, panic_at, fixed_output)`; `enforcement` does not enter it:

  | Operation                   | `panic_at = anything`  | below `anything`                                                                                     |
  |-----------------------------|------------------------|------------------------------------------------------------------------------------------------------|
  | cannot fail (gives `T`)     | `T`                    | `T`                                                                                                  |
  | can fail                    | `T`, panic on failure  | operators: `Result<T, E>`; forms with a fixed output (named forms, `*Assign`, `Step`, `map`) omitted |

  Traits that fix the output to `T` (`*Assign`, `Step::forward`,
  `Step::backward`) exist only where the operation cannot fail or a failure may
  panic (R8). Whether a regular form panics or returns an error never depends on
  what `checked_op` returns (L9). There is no free-form output-type setting, and
  panicking is not a profile (L13).

- **`Step` (R13, confirmed 2026-11-28).** `Step` overrides `forward` and
  `backward` through `compute`. At `panic_at = anything`, `int`'s follow the
  primitive's `Step` (a panic under `overflow-checks`, a wrap otherwise);
  `sequential`'s and `strict`'s panic with typekin's message in every build.
  Below `anything` an overflowing step is a reported failure `Step` cannot
  return, so `with = range` is an error at `panic_at = nothing`. Fixes
  `master@23254e2:PLAN_9.md` B3 and B4.

- **No operation helpers (L16).** Each form carries its own body, shared per
  right-hand side through `{Op}Rhs`. The helpers only deduplicate: they have
  validated every call since the first commit (`ce1d57a`), so chaining them
  never deferred validation (ADR 0022 rejected "validate only the final value of
  a chain"). The `fn_math_*` flags go with them (fixes
  `master@23254e2:PLAN_9.md` B2), and so do `_eq`, `_cmp` and
  `fn_op_eq`/`fn_op_cmp` (L35).

- **Removal** keeps the existing convention: each named form is a
  `zz_lib::Forward`, removed with `without = fn_pow` or
  `without = fn_checked_add`.

## Rejected alternatives

- **`Result` in place** (L8, L12's and L33's 2026-11-08 clauses, L29). A
  fallible regular form changing its signature with the level or with a proof.
  Superseded by ADR 0028 and L44: below `anything` a form that can fail is
  omitted, checked forms are the fallible alternative, and no signature depends
  on a proof.
- **`try_op` beside `checked_op`.** Core's naming wins (L42).
- **Inherent duplicates of operators** (`add()` beside `impl Add`). `a.add(b)`
  and `a + b` would behave differently (L11).
- **A helper function per operation.** Deduplication only; it hides the body
  from the form and costs a call at opt-level 0 (L16).
- **Checked forms on `Self` only.** `checked_op<R>` follows its operator's
  right-hand sides (Q42).

## Consequences

- Stable `const` code loses today's `checked_*` (Q42): they were stable
  `const fn`s taking `Self`; `checked_op<R>` is `const` only with its operator,
  which needs `konst = nightly`.
- An operator's checked form exists under `without = core_int`.
- The defaults keep today's `a + b`: README, examples and `src/e2e` are
  unchanged by this ADR.
- [INFERENCE] The unwrap of a computation that always gives `Ok` folds away at
  opt-level ≥ 1; `master@23254e2:PLAN_1.md` Phase 2's assembly tests check it.
- Implementation: `master@23254e2:PLAN_1.md` Phases 2 and 4.
- Phase 2 (done): every binary operator with an operand dispatches through its
  `{Op}Rhs` trait (`make_rhs_traits`, `rhs_impl`, `rhs_operator_impl`,
  `rhs_assign_impl` in `src/integral_friend.rs`; `make_operator` in
  `src/integral_impls.rs`), for wrappers with and without facets. A friend
  slot's impl is a blanket `impl<T: Cap + Seal> {Op}Rhs for T`, so the trait
  takes the visibility of the items beside the annotated one: the operator impl
  names its `Output`, and a public trait would put a less visible `Output` into
  a public interface (E0446). The trait and its impls are `const` when the
  operator or one of its assignments is (`rhs_konst`). Shifts by a raw amount
  and the unary operators carry their body inline (`make_inline_operator`). The
  helpers, `helper_name`, `fn_math_*`, `_eq`, `_cmp`, `fn_op_eq` and `fn_op_cmp`
  are gone. `Step::forward`/`backward` come from `OpRef::StepOrPanic` (`int`
  calls the primitive's, the wrapping profiles its `_overflowing`, `sequential`
  its `_checked` with the `Overflow` literal); `range` is rejected wherever
  `panic_at` reports the step's overflow: at `nothing`, and for `sequential`
  below `anything`.
- Phase 4 (done):
  - An operator's checked form is named by its `OpSpec` row's `checked` column
    (`checked_add`, `checked_bitor`, `checked_not`; the `checked_bitand`,
    `checked_bitor`, `checked_bitxor` and `checked_not` names are new
    `FnName`s). A binary operator's `{Op}Rhs` trait gains `type Value` and the
    checked method; every slot's impl computes `OpRef::Checked` (the operator at
    `panic_at = nothing`, so `None` wherever the regular form fails or panics)
    and validates through `_make`/`_make_proven`, or hands the raw result to its
    `produce` callback. The target gets
    `checked_add<T: AddRhs>(self, rhs: T) -> Option<T::Value>`
    (`rhs_checked_form`). Shifts by a raw amount and the unary operators carry
    it inline (`checked_shl(self, rhs: usize)`, following its operator rather
    than core's `u32`).
  - Existence (`has_checked_form`): the operator is generated and some slot can
    fail before proofs (a validated `Self` result, or a computation rustc or
    `sequential` can make panic), or `with = checked_all`. Bit operators and
    wrapping `+` of an unvalidated type get none by default.
  - The `CORE_INT` rows `checked_add`, `checked_sub`, `checked_neg`,
    `checked_mul`, `checked_div`, `checked_rem`, `checked_shl` and `checked_shr`
    are gone: the operators own them. The other `checked_*` rows stay, named as
    in core, and are the checked forms of their rows (`CheckedForm::Row`).
    `CoreFwd::checked` is `None` for raw results, `Option`s, tuples,
    constructors, `strict_*` and float `clamp`, and `Generated` for the other
    `Self` results: `checked_{name}` (`Form::Checked`,
    `IntegralName::CheckedFn`), generated where the row can fail before proofs
    (validation, or a panicking primitive function: `checked_wrapping_div`) or
    under `checked_all`.
  - Removal: an operator's checked form is a `Forward` keyed by its `FnName`
    (`without = fn_checked_add`); a generated forward form by
    `(Form::Checked, name)` (`without = fn_checked_wrapping_div`).
  - `_make` is always generated; `const` where the forwards are or where
    `helper_konst` says.
  - `prove = [...]` names operators by their `math_*` flags; it no longer takes
    `checked_add` and the other operator checked forms.

## Sources

- `master@23254e2:PLAN_1.md` (2026-11-08, reworked 2026-11-28); the user's
  answers of 2026-11-08 and 2026-11-28 (R1-R14, Q42, the spelling `checked_all`)
- `master@23254e2:PLAN_9.md` §1 (B2-B4)
