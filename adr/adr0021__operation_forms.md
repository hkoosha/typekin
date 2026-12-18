# ADR 0021: Operation forms: regular and checked

- Status: Accepted (implemented)
- Date: 2026-11-28 (revised 2026-12-14)
- Related: `typekin-macros/src/integral/impls.rs` (`has_checked_form`, `can_fail`, `operator_checked_forms`,
  `inline_checked_form`, `checked_result`, `make_operator`), `typekin-macros/src/integral/friend.rs` (`rhs_trait_decl`,
  `rhs_checked_method`, `rhs_checked_form`), `typekin-macros/src/integral/forward.rs` (`has_checked_forward`,
  `checked_fwd_tokens`, `option_constructor`), `typekin-macros/src/integral/compute.rs` (`OpRef::Checked`,
  `OpRef::CheckedForward`, `OpRef::Next`), `typekin-macros/src/zmachinery/zz_forward.rs` (`CheckedForm`, `CORE_*`),
  `typekin-macros/src/zmachinery/zz_values.rs` (`OpSpec`), `typekin-macros/src/integral/flags.rs`
  (`IntegralFlag::CheckedAll`, `IntegralFlag::FnCheckedNext`, `IntegralName::CheckedFn`, `IntegralName::CheckedNextFn`),
  `typekin-macros/src/integral/proof.rs` (`prove_target`); ADR 0005, ADR 0007, ADR 0008, ADR 0009, ADR 0010, ADR 0014,
  ADR 0018, ADR 0019, ADR 0020, ADR 0022, ADR 0028, ADR 0038

## Context

An operation that can fail (an invalid result, overflow, division by zero) has two audiences: code that treats the
failure as a bug and wants `a + b`, and code that expects the failure and wants to branch on it without changing the
whole type's API. Core integers answer with `+` beside `checked_add`. Typekin's operations add failures core does not
have (validation), and the `checked` overlay (ADR 0008) changes what the regular form returns, so the rule for which
forms exist, and what each returns, must hold for every operation, operator or named method alike.

## Decision

### Two forms

Every operation has up to two forms per right-hand side, both starting from the computation of ADR 0020, which gives `T`
or a failure:

+----------------+--------------------------------------------+-------------------------------------------------------+
| Form           | Returns                                    | Behavior                                              |
+================+============================================+=======================================================+
| Regular form   | `T`; under the `checked` overlay,          | The trait impl (`impl Add`) where a trait exists, the |
|                | `Result<T, E>` for operators, or omitted   | named method (`pow()`) otherwise: the computation,    |
|                |                                            | then the translation (ADR 0020).                      |
+----------------+--------------------------------------------+-------------------------------------------------------+
| `checked_op()` | `Option<T>`                                | Checks every precondition first and validates, at     |
|                |                                            | every setting, and never panics on a failure. Named   |
|                |                                            | as in core.                                           |
+----------------+--------------------------------------------+-------------------------------------------------------+

- `T` is the form's value type: `Self`, or the `produce` target for operators (ADR 0020); a named form keeps its own
  (`Self` for `pow`, `u32` for `ilog2`, `(Self, bool)` for `overflowing_add`). `E` is `Option<Raw>`, or the generated
  error under `error = Name` (ADR 0007).
- **Can fail** means the computation still contains a typekin check that reports failure (`Body::fails`). Checks left to
  rustc (ADR 0009) do not count.
- Whether a regular form panics or returns an error never depends on what `checked_op` returns, and no form's signature
  depends on a proof. There is no free-form output-type setting; only the `checked` overlay changes what a regular form
  returns.

### One regular form

- Where a trait exists, the trait impl is the regular form; no inherent method duplicates it, whatever its signature (no
  `add()` beside `impl Add`), since method-call syntax prefers inherent methods. Exception: bitflag's `union`,
  `intersection` and `symmetric_difference` stay as stable `const fn`s (ADR 0028). The float `min`, `max` and `clamp`
  forwards exist only on a float without `Ord` (`Gate::Unordered`), so they never shadow `Ord`'s methods.

### Checked forms

- `checked_op()` returns `Option<T>` at every setting and is never nested; there is no `try_op`. A `produce` target that
  is itself `Option` or `Result` is an ordinary value type and comes back nested. Construction and conversion keep std's
  `try_` convention (`try_make`, `try_of`, `try_into_*`).

- **Operators.** An operator's checked form is named by its `OpSpec` row's `checked` column (`checked_add`,
  `checked_bitor`, `checked_not`) and exists with the operator, whatever `core_*` says. It exists where the operator is
  generated and some slot can fail before proofs (a validated `Self` result, or a computation rustc or `sequential` can
  make panic), or under `with = checked_all` (`has_checked_form`). Bit operators and the wrapping `+` of an unvalidated
  type get none by default.

- **Inline dispatch.** A binary operator's `{Op}Rhs` trait (ADR 0020) gains `type Value` and the checked method. Each
  slot's impl computes `OpRef::Checked` (`None` wherever the regular form fails or panics) and validates through `_make`
  (or `_make_proven`, ADR 0005), or produces the raw or callback result. The wrapper gets one inherent method over the
  generated operands, `const` exactly when the operator is:

  ``` rust
  // `const fn` with `T: [const] AddRhs` where the operator is `const`
  pub fn checked_add<T>(self, rhs: T) -> Option<<T as AddRhs>::Value>
  where
      T: AddRhs,
  ```

  Shifts by a raw amount and the unary operators carry their checked form inline: `checked_shl(self, rhs: u32)`, as
  core's, and `checked_neg(self)`, `checked_not(self)`.

- **Facet dispatch.** With `with = external`, each selected operator whose checked method forwards to the facet crate gets one
  empty impl of a single-method extension trait (ADR 0038). For example, `CheckedAdd<Token>` supplies:

  ``` rust
  fn checked_add<R>(self, rhs: R) -> Option<<Self as AddRhs<R, Token>>::Value>
  where
      Self: AddRhs<R, Token>,
  {
      <Self as AddRhs<R, Token>>::checked_add(self, rhs)
  }
  ```

  The token belongs to the trait. With `use typekin::facet::prelude::*`, both `x.checked_add(y)` and `W::checked_add(x, y)`
  infer it from the wrapper's impl. The result projects `Value`, not `Output`: a regular `Result<T, E>` under `checked`
  still has `Option<T>` as its checked form. The same method reaches a concrete `{Op}Rhs` proof override, even when no
  operand uses a facet default.

  Checked shifts take `u32` and checked unary methods take no argument; their extensions call `Shift` or `Unary` only
  where those supply the body. A domain-specific inline unary or shift body, `saturating` under `checked`, and all
  inline forms keep their inherent checked methods. There is no inherent copy of a moved method.

- **Forwards.** Core's own `checked_*` forwards are the checked forms of their rows (`CheckedForm::Row`: `checked_pow`
  for `pow`). An integer row whose `Self` result has no core counterpart gets a generated `checked_{name}`
  (`CheckedForm::Generated`, `checked_wrapping_div`) where the row can fail before proofs (validation, or a panicking
  primitive function) or under `checked_all`. None (`CheckedForm::None`) for raw results, `Option`s, tuples,
  constructors, `strict_*`, and float `clamp`, whose bounds panic. A moved facet forward group includes all its
  generated checked twins (ADR 0038); these are not checked operator opt-ins.

- Never a checked form for an assignment operator.

- **Existence is decided from the configuration, before proofs**, so no proof or proof-budget change adds or removes a
  method. `with = checked_all` includes otherwise infallible eligible rows, never a disabled operator. Opting into
  `CheckedAdd` does not opt into `CheckedRem`.

- Checked forms follow their operator and `checked_all`; named forwards follow their group flag (ADR 0022).
  `prove = [...]` names operators by their `core::ops` method (`add`, `div`, `bitand`, `neg`), never by their checked
  forms (ADR 0005).

### `checked_next`

- `checked_next(self) -> Option<Self>` (the preset flag `fn_checked_next`) is the checked form of a counter's `next`
  (ADR 0014): `None` past the primitive maximum or the domain (a hole, a callback), with and without `checked`. It never
  panics on either; only a storage's write test could (ADR 0019).
- It belongs to the counter API (ADR 0014) and is no `CheckedForm` of `next`: `next` is no `OpSpec` or `CoreFwd` row.
- It computes `OpRef::Next { saturating: true }`, the sum `saturating_next` computes, and validates with
  `OnInvalid::None`, which runs in every build (failures reported as values are always checked; ADR 0009). Where `next`
  is proven it builds the successor without validation and carries the "Cannot fail validation" doc line. It is `const`
  exactly when `next()` is (ADR 0010).

### Bodies live in the forms

- Binary forms share their bodies through `{Op}Rhs`; there are no private operation helpers between the computation and
  the form (`_add`, `_neg`, `_{op}_wrapping`, `_{op}_proven`), and no unused `_eq`/`_cmp`. Only emitted bodies that call
  `_make` or `_make_proven` require those construction helpers, independently; facet defaults need neither.

## Rejected alternatives

- **`Result` in place** (the first design): a fallible regular form whose signature changes with a proof, or with a
  setting between panicking and the `checked` overlay (ADR 0008). Checked forms are the fallible alternative with and
  without `checked`, and no signature depends on a proof.
- **`try_op` beside `checked_op`.** Core's naming wins.
- **Inherent duplicates of operators** (`add()` beside `impl Add`). `a.add(b)` and `a + b` would behave differently, and
  method-call syntax would pick the inherent one.
- **Float `min`, `max` and `clamp` forwards beside `Ord`.** They shadowed `Ord`'s methods, which select one of the valid
  operands and need no validation.
- **A helper function per operation.** Implemented first and removed: deduplication only; it hides the body from the
  form and costs a call at opt-level 0. The helpers validated every call since the first commit (`ce1d57a`), so chaining
  them never deferred validation. Their removal flags (`fn_math_*`) could remove a helper an operator still called.
- **Checked forms on `Self` only** (forwards `checked_add` … `checked_shr`, off by default under most overlays).
  `checked_op<R>` follows its operator's right-hand sides and exists with the operator.
- **No checked form for `next`.** By default `next()` panics at the end of the domain, and `saturating_next()` does not
  say that it stopped; consumers would make the whole wrapper `checked` to get a non-panicking increment, changing the
  signature of every other operation.
- **Removing single checked forms by name.** The operator flags and `checked_all` already decide them (ADR 0022).

## Consequences

- Stable `const` code has no checked operator forms: `checked_op<R>` is `const` only with its operator, which needs
  `konst = nightly` (ADR 0010) and, for facet traits, `facet_nightly`. A moved forward group likewise needs nightly for
  constant calls; inline core-named `checked_*` forwards are as `const` as their rows.
- Import the facet crate extension trait or its prelude for a moved checked method. Operator syntax (`+`, `+=`, …) and
  retained inherent methods need no import. `checked_next` remains part of the counter API, not an operator opt-in.
- An operator's checked form exists with every `core_*` group off.
- The defaults keep `a + b`: a default type's operators panic on failure and have a `checked_*` beside them.
