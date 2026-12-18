# ADR 0020: Operation model

- Status: Accepted
- Date: 2026-11-04 (revised 2026-12-14; 2026-12-15: slot plans, placement, `Constructor`)
- Related: `typekin-macros/src/zmachinery/zz_values.rs` (`OpSpec`, `OPS`), `typekin-macros/src/integral/overlay.rs`
  (`RhsKind`, `Slot`), `typekin-macros/src/integral/cfg.rs` (`settle_slots`, `Level::slot`, `translate`,
  `settle_panic_at`), `typekin-macros/src/integral/flags.rs` (`IntegralFlag::Assign`, `IntegralFlag::of_op`),
  `typekin-macros/src/integral/compute.rs` (`Maker::compute`, `Body`), `typekin-macros/src/integral/maker.rs`
  (`Maker::construction`), `typekin-macros/src/integral/conv.rs` (`Produce`), `typekin-macros/src/integral/friend.rs`
  (`rhs_impl`, `rhs_forwards`, `facet_operand_sets`, `facet_slot_group`, `slot_dispatches`),
  `typekin-macros/src/integral/impls.rs` (`make_operator`, `impl_rel_friends`), `typekin-macros/examples/my_tcp.rs`,
  `typekin-macros/src/ztests/e2e/test_integral_generic.rs` (`caller_operators`), `xscript/rhs_bench/bench.py`,
  `xscript/macro_cost_bench/bench.py`; ADR 0001, ADR 0005, ADR 0007, ADR 0008, ADR 0009, ADR 0012, ADR 0013, ADR 0014,
  ADR 0015, ADR 0018, ADR 0019, ADR 0021, ADR 0024, ADR 0028, ADR 0038

## Context

Every generated function or trait impl that computes a value (an operator, a `core` forward, a `Step` method, a fold, a
constructor) has to decide the same things: what it computes on the raw values, against which right-hand side, with
which arithmetic, whether that can fail or panic, how the result is validated and stored, and what a failure becomes.
Written separately per emitter, these decisions drift apart.

An operator also has several right-hand types: the wrapper itself, its own primitive, and friends (ADR 0024). They share
one operator trait (`Sub<R>`), and a caller may want to add a right-hand type of their own, or a right-hand type whose
result has another type (`point - point -> offset` beside `point ± offset -> point`).

## Decision

### Five stages

Every generated operation passes through five stages, each with one owner:

+---------------+----------------------------------------------------------------------+------------------------------+
| Stage         | Owner                                                                | Varies by                    |
+===============+======================================================================+==============================+
| Operation     | an `OpSpec` row of `OPS` (operators), a `CoreFwd` row (named forms), | identity, arity, flags,      |
|               | an ingress constructor                                               | constness group, how it can  |
|               |                                                                      | panic                        |
+---------------+----------------------------------------------------------------------+------------------------------+
| Right-hand    | a `Slot` of the wrapper's `Slots` (`RhsKind`, arithmetic, `produce`, | same type, raw amount,       |
| side          | `assign`)                                                            | friend, none; arithmetic;    |
|               |                                                                      | `produce`                    |
+---------------+----------------------------------------------------------------------+------------------------------+
| Computation   | `Maker::compute(OpRef) -> Body { tokens, fails, panics }`            | overlay arithmetic, the      |
|               |                                                                      | `checked` overlay, proofs    |
+---------------+----------------------------------------------------------------------+------------------------------+
| Construction  | `Maker::construction` (`Validation`, `Check`, `OnInvalid`),          | validate, proven, `Within`;  |
|               | `StoragePlan`                                                        | the storage                  |
+---------------+----------------------------------------------------------------------+------------------------------+
| Form          | `translate(fails, panic_at, fixed_output)` and one form emitter      | trait impl or named method,  |
|               |                                                                      | assignment, `Step`           |
+---------------+----------------------------------------------------------------------+------------------------------+

- **Computation.** `Maker::compute` alone writes an operation's computation (an operator with its slot, a forward row, a
  checked form, a `Step` method, `next`, a fold) and says in its `Body` whether the result can fail (an invalid `Self`,
  or no result) and whether the computation itself can panic (rustc's overflow, division and shift checks,
  `sequential`'s panic, a forward row's `panics` column). Proofs (ADR 0005) and the `checked` overlay (ADR 0008) enter
  here; rustc's own checks stay as rustc emits them (ADR 0009).

- **Construction.** Every constructor is a call of `Maker::construction` with its `Check` (validate, a test guarded by
  debug assertions for a clamped value, or a proof's `debug_assert!`) and `OnInvalid` (`Err`, `None`, a panic literal, a
  fallback value), never a hand-written check. Every value passes through `StoragePlan` (ADR 0012). Constructors are the
  identity operation: `try_make`, `map` and `try_map` (ADR 0018) go through Construction and Form as `+` does; ingress
  keeps its own panic messages (ADR 0007).

- **Every operation validates its own result.** An operator's `Self` result is validated before it is returned, unless a
  proof shows it valid (ADR 0005); each call in a chain is one operation.

- **Form.** `translate` alone decides whether a form exists and what a failure becomes:

  +---------------------------------------------------------+-------------------------------+------------------------+
  | Body                                                    | without `checked`             | `checked` overlay      |
  +=========================================================+===============================+========================+
  | cannot fail                                             | `T` (`Pass`)                  | `T` (`Pass`)           |
  +---------------------------------------------------------+-------------------------------+------------------------+
  | can fail, free output (operators)                       | `T`, panic on failure         | `Result<T, E>`         |
  |                                                         | (`Unwrap`)                    | (`Pass`)               |
  +---------------------------------------------------------+-------------------------------+------------------------+
  | can fail, fixed output (named forms, `*Assign`, `Step`, | `T`, panic on failure         | omitted (`None`)       |
  | `map`, `of`)                                            | (`Unwrap`)                    |                        |
  +---------------------------------------------------------+-------------------------------+------------------------+

  A function never changes its signature with the `checked` overlay (ADR 0008). Emitters do not branch on it (the
  internal `PanicAt`) or on a proof; they read the slot, the `Body`, and the `Translation`, and derive the function
  attributes from them (ADR 0019).

- **Decisions are made once.** `Maker::slot_plan(operator, slot)` makes a `SlotPlan`, memoized per `Maker`: its
  `SlotProofs` (the regular result proven, the checked result proven, `sequential`'s check proven impossible, all over
  the accepted domain) and its `Placement`, where the body lives: `Inline` (no facet operators), `FacetDefault` (the
  facet's body, selected by an empty marker; every saturating slot), or `FacetOverride` (a per-type override with
  the inline body, because a proof or a removed check makes the regular or the checked body the domain's). `compute`
  reads the proofs; the `{Op}Rhs` impls, the facet crate's `Unary`/`Shift` dispatch, the facet crate operation selection, the
  checked forms and the proof doc lines read the plan; none asks a proof again. Forward rows have the same three
  placements (`Maker::forward_placement`), and so does the counter (`Maker::counter_placement`). A computed result's
  constructor is a `Constructor` that names why the value is valid: `Panicking` and `Reporting` validate, `Unvalidated`
  has nothing to validate, `Proven` builds through `_proven`, and `Direct` builds `Self` without a call where a proof
  holds and the type has no `_proven`. The plan is compile-time machinery only: it holds no tokens and adds nothing to a
  wrapper. The cutover changed no generated code: rustc's expansion of the `e2e` target was byte-identical before and
  after.

- The emission order follows the tables: rows in `OPS` order, each row's slots in slot order, regular form before
  assignment. Facet forwards shared by a row follow its slots. See ADR 0001 for what is promised about order.

### One root configuration builds every slot

- `settle_slots` builds every operator's slots once from the root configuration (`Level::slot`). A slot exists only
  where the overlays keep the operator (its preset flag `math_*`, which no `with` names; ADR 0014). Per operator:

  - arithmetic operators: the same type (`self_math`), then `RhsKind::Friend(Math)`;
  - bitwise operators: the same type (`self_bit`), then `RhsKind::Friend(Bit)`;
  - shifts: a raw `u32` amount (`RhsKind::Amount`), as core's `checked_shl`, `rotate_left`, and `pow` take; a literal
    amount infers it;
  - unary operators: `RhsKind::Unary`.

  A generic wrapper has no same-type slot: a separate `Self` impl would overlap its friend impl, so it is its own `Math`
  or `Bit` friend instead.

- The root's `produce` and its overlay's arithmetic (ADR 0014) apply to every right-hand side: the wrapper, its own
  primitive, and every friend holding the slot's capability. There is no per-right-hand-side configuration.

- A right-hand type with an output or an arithmetic of its own is the caller's hand-written impl, which builds through
  `make`/`try_make`, so validation and the invariant are the same as for a generated operator; the value field is
  private and hidden (ADR 0013), so it cannot build otherwise:

  ``` rust
  // `SeqPoint - SeqPoint -> SeqOffset` is generated (ADR 0015); `point ± offset` keeps the point.
  impl<D: Direction> core::ops::Add<SeqOffset<D>> for SeqPoint<D> {
      type Output = Self;

      fn add(self, offset: SeqOffset<D>) -> Self {
          return Self::make(self.raw().wrapping_add(offset.raw() as u32));
      }
  }
  ```

### Binary dispatch: a body per slot

- **`{Op}Rhs`.** Each arithmetic or bitwise binary operator dispatches through its own trait, `{Op}Rhs` (`type Output`,
  the operator's method, and, where the operator has a checked form, `type Value` and the checked method; ADR 0021). A
  slot decides the body: the raw operands, the computation, then construction or the `produce` callback. A friend slot
  with no friend holding the capability emits nothing (`slot_dispatches`).
- **Inline**, the right-hand type is `Self` in `{Op}Rhs`. One blanket `impl<T: Cap + Seal> {Op}Rhs for T` holds the body
  for the friends with that capability.
- The inline trait is `#[doc(hidden)]` and as visible as the items beside the annotated one: the checked form names its
  `Value`, and a private trait is rejected where a public wrapper exposes that projection, while a more visible trait
  would put a less visible `Output` into a more visible interface (E0446). The trait and its impls are `const` exactly
  when the operator is.
- **Under `with = external` the dispatch traits are the facet crate's** (ADR 0038): the wrapper is `Self` and the right-hand type
  a parameter (`facet::{Op}Rhs<R, Token>`), since the orphan rule rejects the inline shape outside the wrapper's crate. The
  facet's default uses the wrapper's aspects (arithmetic, level, output). `MathSlots` and `BitSlots` select a body per
  operator, independently for same-type and friend slots. A proof that changes either the regular or the checked body
  gets a concrete `facet::{Op}Rhs` override for each affected operand, never a blanket over the capability: that would
  overlap the facet impl and extend the proof to other types. A same-type proof says nothing about a friend.

### Which operands get an operator

- **Inline**, each right-hand type gets its own `impl core::ops::{Op}<R> for W`, forwarding to `<R as {Op}Rhs>::op`: the
  wrapper and each enabled friend in resolved order (`rhs_types`). `Output` is written out. A bound on `R: {Op}Rhs`
  would shadow the impl's `Output` (rust-lang/rust#152409), so a `const` friend's impl instead requires
  `R: [const] Seal`.

- **With facet dispatch**, the wrapper's crate emits one covered impl per enabled binary operator with operands,
  regardless of how many friends qualify. The facet crate cannot implement a foreign trait for an arbitrary wrapper. For
  example, with paths abbreviated and `Self` output:

  ``` rust
  trait __MathRhs<W: facet::Aspects>:
      facet::ApplyAdd<W, __Token> + facet::ApplySub<W, __Token> {}
  impl<D: Direction> __MathRhs<SeqPoint<D>> for SeqPoint<D> {}
  impl<D: Direction> __MathRhs<SeqPoint<D>> for u32 {}

  impl<D: Direction, R: __MathRhs<Self>> core::ops::Sub<R> for SeqPoint<D>
  {
      type Output = Self;

      #[inline(always)]
      #[track_caller]
      fn sub(self, rhs: R) -> Self::Output {
          R::apply_sub(self, rhs)
      }
  }
  ```

  The local bound both selects operands and implies dispatch. The expansion declares `__MathRhs<W>` and `__BitRhs<W>`
  only as needed beside `__Token` in `const _: ()`. Each admits exactly the resolved operands for that capability,
  respecting `self_math` and `self_bit` independently, integer `Math` implying `Bit`, and pointer-width gates. Generic
  `Self` comes through friendship once. A `Make` friend alone does not qualify. Neither a hand-written operator nor a
  token-generic facet capability implements the local marker.

  A `where W: SubRhs<Self, Token>` clause on the marker would not be implied at its use sites. Instead the facet
  provides `ApplySub<W, Token>` on the operand, a supertrait that forwards to `W`'s `SubRhs` (ADR 0038). The marker
  lists only enabled rows, with `[const]` supertraits under nightly constness. The runtime checks the dispatch output
  against the wrapper's level and production policy. Each operator still writes `type Output` explicitly, including
  callback outputs and reported errors. A shared forward tracks the caller if any admitted slot can panic and claims a
  proof only if it holds for all of them.

- **Coherence depends on the complete wrapper type**, not on hiding the marker. With `Other<D>: __MathRhs<D>`, a
  downstream crate could supply its own `D` as a local trait argument. With `Other<D>: __MathRhs<SeqPoint<D>>`, `D` is
  covered on both sides by ordinary non-fundamental structs. Making `D` local makes neither struct local. Thus a caller
  can still add `Sub<Other<D>>` with a different output and a separate `SubAssign<Other<D>>`. A downstream owner of a
  local operand can likewise add `Sub<Local>` and `SubAssign<Local>` for the provider's wrapper.
  **Open operand families are not supported beside the covered impl** (see Evidence).

- This rule applies to facet-dispatched integer, float and bitflag value operators. `saturating` under `checked` stays
  inline (ADR 0038). Shifts by `u32` and unary operators retain their own concrete impls, calling `Shift` or `Unary`
  where the facet crate supplies the body.

- **Comparisons stay concrete**: each `Rel` friend `R` gets its own `PartialEq<R>` and `PartialOrd<R>`
  (`impl_rel_friends`). A blanket would restrict caller impls; under `external` the `PartialOrd` bodies forward to the
  facet's `Compare` (ADR 0038). A friend type that names the wrapper's generic parameters (a generic wrapper comparing
  with itself) bounds its impls on `R: Seal + Copy` (`[const] Seal` where they are `const`, the facet crate's seal under
  `facet`), so they exist where those hold. A concrete friend's impls are bounded on `R: Copy` alone: the bound names no
  parameter, and for a friend without `Copy` it is false, so the impl is ill-formed and rustc reports only the missing
  `Copy` (beside `assert_copy`'s, ADR 0024) instead of also borrow-checking the body's `*__rhs` ("cannot move out of a
  shared reference"). Its seal bound would hold or fail with the seal impl, so it is left out. What `Rel` means, its
  `Copy` requirement, and the primitive comparing on the left are ADR 0024; same-type comparison is ADR 0019.

- A bitflag enum's own bit operators with its root `Bit` friends (`impl<T: FlagBit + FlagSeal> BitAnd<T> for MyFlag`;
  under `external`, `T: facet::Bit<V, Token>` with the root's own token) keep their separate blanket impl (ADR 0028).

### `produce`

- `produce = conversion(_) -> T` (default `Self`; `Self(_) -> Self` spells the default and calls nothing) is the output
  policy of every slot. `_` is the required placeholder for the argument.
- **The callback takes the raw result**: it is a `fn(Raw) -> T`, called once on the operation's raw result, computed
  with the slot's arithmetic but never validated as `Self`, so neither the domain, the `valid` callbacks, nor `NonZero`
  storage reject it; only the target validates. A point's difference is not a position.
- **`produce = P`**, the wrapper's own primitive (`produce = f64` on `struct SensorValue(f64)`), outputs that raw result
  without a callback: the slot's arithmetic, `const` wherever the operator is. A different primitive is an error (a
  callback converts), as is any other bare path. No overlay defaults to it.
- Under the `checked` overlay a non-`Self` output is still `Result<T, _>`, failing only where the operation has no
  result (the `Arithmetic` variant, or `None`); such slots have no validating helper, closure proof, or "Cannot fail
  validation" doc line.
- Bitflag's nested `integral = [..]` rejects `produce`, the primitive form included (ADR 0028).

### Assignments follow their operator

- One flag, `assign`, on by default. A slot's assignment exists beside its operator when the operator is binary, the
  output is `Self`, and `assign` is on. An assignment cannot report a failure, so the `checked` overlay turns `assign`
  off (`settle_panic_at`).
- Assignments use the same operand bound and constness as their operator: one impl per right-hand type inline, one per
  enabled assignment for covered operators. Their bodies use the operator (`*self = *self + rhs`), including for shifts.
  The slot's assignment decision is still required; a caller's `Add<Other, Output = Self>` does not grant
  `AddAssign<Other>`.
- `without = assign` removes every assignment. An explicit `with = assign` is an error beside a non-`Self` `produce`
  ("produce cannot generate assignment operators"), under the `checked` overlay ("assign cannot report failure; the
  `checked` overlay removes assignment operators"), and where no operator would carry one (`nominal`, `limit`).
- The flag category lists (`RESTRICTED_OPERATORS`, `UNSATURATED`, `ADDITIVE_MATH`, …) name operators only.
  `IntegralFlag::of_op` returns the operator flag.
- Bitflag value types take the flag through `integral = [without = assign]`.

## Evidence

### Addition on each backend

The record of `+`, `+=`, and `checked_add` the slot plan was cut over against (2026-12-15), read from rustc's expansion
of these declarations and pinned by `typekin-macros/src/ztests/e2e/test_facet_paired.rs`, which compares the results and
errors of the inline and `facet` twins. `Bonus` is `domain = ..=10`; the `facet` twin of each type adds `with = external`.

- `domain = ..=100, friend = _(Bonus) -> Math`. Inline: `Add<Total>`, `Add<Bonus>`, and `Add<u8>`, output `Total`, a
  validated body that panics with `Total: value not in ..=100`, `AddAssign` for each right-hand type, and an inherent
  `checked_add` returning `Option<Total>`. `facet`: one covered `Add<__T>` over `facet::AddRhs<__T, Token>` and
  `AddAssign<__T>`, the facet crate's default body (`Placement::FacetDefault`) with the same panic, and `checked_add` as
  the facet crate's trait method, returning the same `Option`.
- `overlay = checked, domain = 1..=100`. Inline: `Add<Score>` and `Add<u8>`, output `Result<Score, Option<u8>>`
  (`Err(Some(v))` for an invalid result, `Err(None)` for none), no `AddAssign` (it would have to panic), and
  `checked_add` returning `Option<Score>`. `facet`: the covered `Add<__T>` with the same `Result`, the level `Reports`, no
  `AddAssign`.
- `domain = 1..=100, produce = u8`. Both: output `u8`, the raw result, never validated as `Self`; no `AddAssign` (the
  output is not `Self`); `checked_add` returning `Option<u8>`.
- `domain = ..=127, prove = [add]`. Inline: output `Self`, built through `_proven` (`Constructor::Proven`). `facet`: the
  covered `Add<__T>` with an override per declared right-hand type (`Placement::FacetOverride`).

The intentionally different surfaces: a `facet` type has one covered operator impl (ADR 0038, Consequences) and its
`checked_add` is the facet crate's trait method, which the prelude brings into scope; results, errors, and panics agree.

### Limits of covered impls

In separate compiler probes on stable 1.100.1 and nightly 1.102.0 (`a27f10be2`), the owner of `W<D>` could add either
`impl<D: Direction> Sub<D> for W<D>` or `impl<D: Direction, E: Extra> Sub<E> for W<D>` beside concrete `Sub<W<D>>` and
`Sub<u32>` impls when the generated operands did not satisfy those bounds. Both conflicted with a covered `Sub<R>`
(E0119), even with the local marker and the dispatch output equality. Wrapping `R` in another local type avoided the
first conflict, not the second: `E` can be open even on a non-generic wrapper. We accept that restriction for facet
dispatch in exchange for a fixed number of operator impls as friends are added. Use inline operators where
caller-defined open families must coexist with generated operands.

On the default `u32` workload of `xscript/rhs_bench/bench.py --facet`, the expansion has 21 `core::ops` impls instead of
37: eight binary operators and eight assignments, four shift forms, and `Not`. It adds two local eligibility traits with
four impls. The four group impls replace 16 slot impls; each group still names its choice per operation. See ADR 0038
for whole-expansion measurements, including those selections.

### Concrete against the original blanket impls

Model (plain Rust, rustc 1.102.0-nightly, `--emit=metadata`, median of 5): 200 generic wrappers × 8 binary operators,
each right-hand side with a concrete `{Op}Rhs` impl, blanket against concrete `core::ops` impls. It isolates the impls
and exaggerates them, since real wrappers emit much else besides.

+-------------------------------+---------+----------+
| Right-hand sides per operator | blanket | concrete |
+===============================+========:+=========:+
| `Self` + primitive            | 0.403 s | 0.433 s  |
+-------------------------------+---------+----------+
| \+ 1 friend                   | 0.498 s | 0.643 s  |
+-------------------------------+---------+----------+
| \+ 4 friends                  | 0.816 s | 1.362 s  |
+-------------------------------+---------+----------+
| \+ 16 friends                 | 2.122 s | 4.217 s  |
+-------------------------------+---------+----------+

The cost per impl grows with the right-hand sides of one operator: rustc checks the impls of one trait for one type
against each other for overlap and selects among them at each use.

Where the time goes (`-Ztime-passes`, one crate of 200 default `#[typekin::integral] pub struct Wn(u32);` with blanket
impls, 4.69 s): `macro_expand_crate` 1.37 s, `type_check_crate` 0.76 s, `MIR_checking` 0.75 s, `coherence_checking` 0.40
s, `generate_crate_metadata` 0.35 s.

Typekin itself (`xscript/rhs_bench/bench.py 200 --runs 3`: N = 200, medians of 3, `.text` of the stripped release
binary, expansion lines non-blank after `expandem --fix`). Blanket is commit `669e0b1`, concrete is the change that
introduced the concrete impls, operators and comparisons:

+-----------+----------+-----------+--------------------+--------------------+----------+-------------+-------------+
| shape     | `check`  | `check`   | `build --release`  | `build --release`  | `.text`  | expansion   | expansion   |
|           | blanket  | concrete  | blanket            | concrete           | B (both) | lines       | lines       |
|           |          |           |                    |                    |          | blanket     | concrete    |
+===========+=========:+==========:+===================:+===================:+=========:+============:+============:+
| `default` | 3.67 s   | 3.65 s    | 3.86 s             | 3.86 s             | 243891   | 397,606     | 414,606     |
+-----------+----------+-----------+--------------------+--------------------+----------+-------------+-------------+
| `friends` | 19.19 s  | 19.97 s   | 19.88 s            | 20.81 s            | 243939   | 1,883,006   | 2,072,006   |
+-----------+----------+-----------+--------------------+--------------------+----------+-------------+-------------+
| `generic` | 3.88 s   | 4.22 s    | 4.07 s             | 4.42 s             | 243891   | 360,806     | 394,806     |
+-----------+----------+-----------+--------------------+--------------------+----------+-------------+-------------+

- `default`: `Self` and the own primitive on each operator, the primitive as the one `Rel` friend: +85 expansion lines
  per wrapper (+4.3%), compile time unchanged within noise.
- `friends`: four typekin `Math` friends besides (six right-hand sides): +10% expansion lines, `check` +4%,
  `build --release` +5%.
- `generic`: a generic wrapper, its own `Math` and `Rel` friend besides the primitive: +170 lines per wrapper (+9.4%),
  `check` +9%, `build --release` +9%.
- The binaries are identical in `.text`: every impl is an `#[inline(always)]` forward to the same `{Op}Rhs` body, or the
  comparison the blanket impl held.

Wall times of three runs on one workstation vary by a few percent; the line counts are exact. The initial move to
concrete impls cost about 85 lines and no measurable compile time for a default wrapper, up to about 10% more lines and
4–9% more compile time with several `Math` friends or a generic wrapper, and no runtime cost. These figures compare the
original blanket with concrete operators and comparisons, not the covered facet impls.

### Friend slots without a friend

A friend slot whose capability no friend holds gets no impls (`slot_dispatches`): before, its blanket `{Op}Rhs` impl was
emitted for no type. Measured 2026-12-12 with `xscript/macro_cost_bench/bench.py --runs 5 --cases sat100` (100
`#[typekin::saturating(domain = 1..=N)] pub struct Sn(u32);`, whose primitive is no `Math` friend; best of 5 of `touch`
and `cargo +nightly rustc --profile check -- -Ztime-passes`, dependencies built, proc macro unoptimized as in the `dev`
profile; rustc 1.102.0-nightly (cb1dc3302 2026-12-11), x86_64-unknown-linux-gnu), against the same tree with
`integral/friend.rs` and `integral/impls.rs` as on `wt/base10` (commit `3a7f03d`): `cargo check` 1.23 s → 1.11 s,
`macro_expand_crate` 0.40 s → 0.35 s, `coherence_checking` 0.094 s → 0.083 s; expansion (`expandem --fix`, non-blank
lines) 107,801 → 94,201. A default integer or bitflag, whose primitive holds `Math` and `Bit`, expands identically
(`bitflag200`, `u32v100`): fewer default operators, not this, is what shortens those.

## Rejected alternatives

- **Blanket operator impls over a bare marker parameter**
  (`impl<D: Direction, T> Sub<T> for SeqPoint<D> where T: SubRhs<D>`), and blanket comparisons
  (`impl<T: Rel + Seal + Copy> PartialEq<T> for W`). Implemented first and replaced: on a generic wrapper a caller's own
  `impl Sub<Other<D>> for W<D>` beside them fails with E0119, "downstream crates may implement trait `SubRhs<_>` for
  type `Other<_>`", because `D` may be a downstream type. Adding that right-hand type required turning the operator off
  and writing every case by hand. A generic wrapper is its own `Rel` friend, so its comparisons failed the same way.
- **Assignments gated only by capability** (`impl<T: Math + Seal> SubAssign<T> for W`). A dispatcher may return a
  different associated `Output`, and a capability alone does not restrict the impl to selected operands.
- **A public `{Op}Rhs` trait the caller implements.** The trait's shape (`Output`, `Value`, the regular and checked
  methods) would become public API, it would need a re-export out of the hidden module (ADR 0013), and on a generic
  wrapper the caller's impl can still overlap the friends' blanket `{Op}Rhs` impl for the same downstream reason.
- **A trait per set of operators ("strata")**: `trait AddRem` with `impl<T: AddRem> Add<T> for W` and
  `impl<T: AddRem> Rem<T> for W`, implemented once per friend. Those are blanket impls: two sets sharing an operator
  (`AddRem`, `AddMul`) collide with each other (E0119 even on a non-generic wrapper). The runtime instead groups choices
  of body, not operator impls. Rust has no trait whose impl provides other trait impls: a supertrait only requires them
  (E0277 "cannot add `F` to `W`"), and a trait alias cannot be implemented (E0404). Neither would reduce the impls rustc
  checks.
- **Facets** (`facet = FACET | [FACET, ...]`): per-right-hand-side identities, each with its own overlay, `Math`/`Bit`
  friends, operation surface and `produce`, the root being the implicit default facet that fills unclaimed slots.
  Implemented first and removed (commit `7eabadc`). Once the operator impls are concrete, a hand-written impl beside
  them compiles (`test_integral_generic::caller_operators`), and facets only added convenience (a generated
  `checked_op`, `+=`, `const` operators, `Result` forms and closure proofs for that type) at the price of a second
  configuration layer: the `facet` key and its site rejections, slot claims and their overlap error, the default facet,
  a capability policy, and a per-overlay facet column. Their one compelling new case, dimensional products, they compute
  wrongly: a facet slot converts the friend into the left-hand primitive and combines the raw values with the left-hand
  overlay's arithmetic. With `Current(u16)` and `Voltage(u16)` in mA and mV, `300 * 300` panicked in debug
  (`attempt to multiply with overflow`) and gave `24464` in release (`90000 mod 65536`); `produce` receives the
  overflowed `u16` and cannot widen it, and the same declaration lost the root's `Current * u16`. A hand-written
  `impl Mul<Voltage> for Current { type Output = Power; … Power::make(self.raw() as u32 * rhs.raw() as u32) }` gave
  `90000` in both builds and kept `Current * u16` (rustc 1.102.0-nightly).
- **A per-friend `produce`** (`friend = f(Offset) -> Math produce Self`). A single-friend facet under another name: the
  same configuration layer and the same left-hand-primitive computation.
- **A TCP-specific `affine = point` mode** (generic phantom fields plus generated point/offset algebra). It encoded one
  application instead of solving per-right-hand-side outputs in general; the user: "Nope. I don't like this." `point` is
  a composable overlay (ADR 0014, ADR 0015).
- **Stacking several `#[integral]` attributes** (core, self and binary overlays on one type). Mixed right-hand sides do
  not need several attributes or a special-purpose macro.
- **Validating the result as `Self`, then converting it with `produce`.** Implemented first and replaced: a point's
  difference is not a position. `Row(i32)` with `domain = 0..144` rejected `10 - 50`, and a finite `f64` point rejected
  `MAX - MIN`, before the offset type ever saw them.
- **`produce` spellings.** `Option<SelfConverter>` for "no output policy" lost to a required converter defaulting to
  `Self(_)`, which calls nothing; `Self` as the converter's argument lost to `_` (the user ruled for the code over the
  design document); `produce = raw` (a new keyword in a position that otherwise holds types) and `produce = _` (`_`
  already means "the argument" in `conv(_)`) lost to the primitive's name, which mirrors `produce = Self` and states the
  output in the declaration.
- **An overlay defaulting to `produce = P`.** An unsigned point (`Row(u32)`, domain `0..144`) would underflow on
  `10 - 50`.
- **One assignment flag per operator** (`assign_add` … `assign_xor`), on by default and independent of whether the
  operator exists. Implemented first and replaced: they only expressed `+=` without `+` or the reverse, which no test or
  example used beyond pinning the flags themselves; ten flags stood beside the ten operator flags, every category list
  repeated each operator twice, and a slot carried a `regular` bit for the operator-less case.
- **No assignment switch at all.** A non-`Self` `produce` already drops assignments, but a type whose operators return
  `Self` may still want them gone (values that are only ever rebuilt, not updated in place).

## Consequences

- A caller's own concrete `Op<Other>`, `OpAssign<Other>`, `PartialEq<Other>`, and `PartialOrd<Other>` can coexist with
  generated impls, also on a generic wrapper (`test_integral_generic::caller_operators`): typekin generates
  `point - point → offset` while the caller writes `point ± offset` (`examples/my_tcp.rs`, `examples/my_sequence.rs`).
  An open `Op<E>` or `OpAssign<E>` can conflict with facet dispatch even when `E` has a user-defined bound.
- A hand-written operator alone gets no generated `checked_op`, `OpAssign`, `const` impl, `Result` form, or closure
  proof; the caller writes what they need. The checked method requires separate dispatch (ADR 0021).
- Dimensional arithmetic (`Current * Voltage = Power`) has no declarative form. Hand-written impls widen and scale
  correctly; a declarative design would be a separate feature (output-typed relations computing in the output's
  primitive).
- Inline, a wrong operand is reported as a missing `Op<R>` impl. With facet dispatch, diagnostics and rustdoc may show
  the local eligibility and facet dispatch bounds; users neither import nor implement the local traits.
- Two declared friend types that can unify (`Foo<D>` and `Foo<u8>`) overlap in the concrete impls or the local
  eligibility impls; their seal impls already do.
- A generated assignment requires its operator: the overlay that removes `^` removes `^=`, and `+=` without `+` is not
  expressible; a type that wants it writes the `AddAssign` impl by hand.
- One generic declaration produces one configuration; behavior that differs per marker needs concrete types (ADR 0015).
