# ADR 0037: Operation forms: regular and checked

- Status: Accepted (implemented)
- Date: 2026-11-28
- Related: `src/integral_compute.rs` (`Maker::compute`), `src/integral_cfg.rs`
  (`translate`), `src/integral_friend.rs` (`make_rhs_traits`, `facet_rhs_impl`),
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
`forward`/`backward`, so core's always-panicking default applies. The
`fn_math_*` flags can remove a helper that an operator still calls. `_eq` and
`_cmp` are emitted and never called.

## Decision

- **Two forms per right-hand-side kind** (same type, raw amount, friend, facet
  slot), both starting from the computation, which gives `T` or a failure:

  | Form           | Returns                                                                                | Behavior                                                                                                                       |
  |----------------|----------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------|
  | Regular form   | `T` at `panic_at = anything`; below it `Result<T, E>` for operators, or omitted        | The trait impl (`impl Add`) where a trait exists, the named method (`pow()`) otherwise: the computation, then the translation. |
  | `checked_op()` | `Option<T>`                                                                            | Checks every precondition first and validates, at every setting, and never panics. Named as in core.                           |

  T is the form's value type: `Self`, a type the operator already produces, or
  the `produce` target for operators; a named form keeps its own (`Self` for
  `pow`, `u32` for `ilog2`, `(Self, bool)` for `overflowing_add`). E is
  `Option<Raw>`, or the generated error under `error = Name` (ADR 0035).

- **Can fail** means the computation still contains a typekin check that reports
  failure (`Body::fails`). Checks left to rustc and `lax`'s guarded checks do
  not count.

- **One regular form.** Where a trait exists, the trait impl is the regular
  form; no inherent method duplicates it, whatever its signature (no `add()`
  beside `impl Add`), since method-call syntax prefers inherent methods.
  Exception: bitflag's `union`, `intersection` and `symmetric_difference` stay.
  The float `min`, `max` and `clamp` forwards, which shadowed `Ord`'s methods,
  are already gone.

- **Checked forms.** `checked_op()` returns `Option<T>` at every setting and is
  never nested; there is no `try_op`. A `produce` target that is itself `Option`
  or `Result` is an ordinary value type and comes back nested. Today's
  `checked_*` forwards are these forms and stay. Operations without a core
  counterpart follow the pattern (`checked_bitor`, `checked_not`,
  `checked_wrapping_div`). An operator's checked form exists with the operator,
  no longer with `core_int`. By default every operation that can fail before
  proofs has one; `with = checked_all` adds one to every other operation; never
  assignment operators, forms that already return `Option`, `Result` or a tuple,
  or `strict_*`. Construction and conversion keep std's `try_` convention.
  Whether a checked form exists is decided from the configuration, before
  proofs, so no proof or domain edit adds or removes a method.

- **Dispatch (decided 2026-11-28).** `checked_op<R>` takes every right-hand side
  its operator takes, through the `{Op}Rhs` traits facets already generate, and
  is `const` exactly when the operator is. Each right-hand side's `{Op}Rhs` impl
  holds the body of the regular form and of `checked_op`; `Add<T>` and
  `AddAssign<T>` forward to it. Wrappers without facets go through the same
  machinery. Unary operators and raw shift amounts keep their own trait impl
  with the body inline.

- **The translation** is today's `translate(fails, panic_at, fixed_output)`;
  `enforcement` does not enter it:

  | Operation                   | `panic_at = anything`  | below `anything`                                                                                     |
  |-----------------------------|------------------------|------------------------------------------------------------------------------------------------------|
  | cannot fail (gives `T`)     | `T`                    | `T`                                                                                                  |
  | can fail                    | `T`, panic on failure  | operators: `Result<T, E>`; forms with a fixed output (named forms, `*Assign`, `Step`, `map`) omitted |

  Traits that fix the output to `T` (`*Assign`, `Step::forward`,
  `Step::backward`) exist only where the operation cannot fail or a failure may
  panic. Whether a regular form panics or returns an error never depends on what
  `checked_op` returns. There is no free-form output-type setting, and panicking
  is not a profile.

- **`Step` (confirmed 2026-11-28).** `Step` overrides `forward` and `backward`
  through `compute`. At `panic_at = anything`, `int`'s follow the primitive's
  `Step` (a panic under `overflow-checks`, a wrap otherwise); `sequential`'s and
  `strict`'s panic with typekin's message in every build. Below `anything` an
  overflowing step is a reported failure `Step` cannot return, so `with = range`
  is an error at `panic_at = nothing`. This fixes core's always-panicking
  `forward`/`backward` default.

- **No operation helpers.** Each form carries its own body, shared per
  right-hand side through `{Op}Rhs`. The helpers only deduplicate: they have
  validated every call since the first commit (`ce1d57a`), so chaining them
  never deferred validation (ADR 0022 rejected "validate only the final value of
  a chain"). The `fn_math_*` flags go with them (fixing the removal of a helper
  an operator still calls), and so do `_eq`, `_cmp` and `fn_op_eq`/`fn_op_cmp`.

- **Removal** keeps the existing convention: each named form is a
  `zz_lib::Forward`, removed with `without = fn_pow` or
  `without = fn_checked_add`.

## Rejected alternatives

- **`Result` in place** (the 2026-11-08 design). A fallible regular form
  changing its signature with the level or with a proof. Superseded by ADR 0028
  and ADR 0036: below `anything` a form that can fail is omitted, checked forms
  are the fallible alternative, and no signature depends on a proof.
- **`try_op` beside `checked_op`.** Core's naming wins.
- **Inherent duplicates of operators** (`add()` beside `impl Add`). `a.add(b)`
  and `a + b` would behave differently.
- **A helper function per operation.** Deduplication only; it hides the body
  from the form and costs a call at opt-level 0.
- **Checked forms on `Self` only.** `checked_op<R>` follows its operator's
  right-hand sides.

## Consequences

- Stable `const` code loses today's `checked_*`: they were stable `const fn`s
  taking `Self`; `checked_op<R>` is `const` only with its operator, which needs
  `konst = nightly`.
- An operator's checked form exists under `without = core_int`.
- The defaults keep today's `a + b`: README, examples and `src/e2e` are
  unchanged by this ADR.
- [INFERENCE] The unwrap of a computation that always gives `Ok` folds away at
  opt-level ≥ 1; the assembly tests check it.
- Implementation, binary operators: every binary operator with an operand
  dispatches through its `{Op}Rhs` trait (`make_rhs_traits`, `rhs_impl`,
  `rhs_operator_impl`, `rhs_assign_impl` in `src/integral_friend.rs`;
  `make_operator` in `src/integral_impls.rs`), for wrappers with and without
  facets. A friend slot's impl is a blanket `impl<T: Cap + Seal> {Op}Rhs for T`,
  so the trait takes the visibility of the items beside the annotated one: the
  operator impl names its `Output`, and a public trait would put a less visible
  `Output` into a public interface (E0446). The trait and its impls are `const`
  when the operator or one of its assignments is (`rhs_konst`). Shifts by a raw
  amount and the unary operators carry their body inline
  (`make_inline_operator`). The helpers, `helper_name`, `fn_math_*`, `_eq`,
  `_cmp`, `fn_op_eq` and `fn_op_cmp` are gone. `Step::forward`/`backward` come
  from `OpRef::StepOrPanic` (`int` calls the primitive's, the wrapping profiles
  its `_overflowing`, `sequential` its `_checked` with the `Overflow` literal);
  `range` is rejected wherever `panic_at` reports the step's overflow: at
  `nothing`, and for `sequential` below `anything`.
- Implementation, checked forms:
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

## Amendment (2026-11-29): `checked_next`

A counter had `next()` and `saturating_next()` but no checked form: at
`panic_at = anything` `next()` panics at the end of the domain, and
`saturating_next()` does not say that it stopped. Consumers switched the whole
wrapper to `panic_at = arithmetic` to get a non-panicking increment, changing
the signature of every other operation.

- `checked_next(self) -> Option<Self>` is the checked form of `next`: `None`
  past the primitive maximum or the domain (a hole, a callback), at every
  `panic_at` and `enforcement` level. It never panics on either; only a
  storage's write test could (`FnAttrs`).
- It is its own flag, `fn_checked_next`, beside `fn_next` and
  `fn_saturating_next`, not a `CheckedForm` of `next`: `next` is no `OpSpec` or
  `CoreFwd` row, and its forms are the counter API's flags. The `counter` preset
  turns it on (`IntegralFlag::COUNTER`), any linear profile may enable it,
  circular profiles deny it, and `nominal` turns it off with the rest of the
  counter API. It does not need `fn_next`.
- It computes `OpRef::Next { saturating: true }`, the sum `saturating_next`
  computes (an `Option` at every level), and validates with `OnInvalid::None`,
  which runs in every build, `lax` included (ADR 0036: failures reported as
  values are always checked). Where `next_proven` holds it builds the successor
  without validation and carries the "Cannot fail validation" line.
- It is `const` exactly when `next()` is (`konst_value`).
