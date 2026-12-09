# ADR 0059: One concrete operator and comparison impl per right-hand type

- Status: Accepted
- Date: 2026-12-09
- Related: `typekin-macros/src/integral/friend.rs` (`rhs_types`, `rhs_operator_header`, `rhs_operator_impls`,
  `rhs_assign_impls`), `typekin-macros/src/integral/impls.rs` (`make_operator`, `impl_rel_friends`, `make_partial_eq`,
  `make_partial_ord`), `typekin-macros/src/integral/profile.rs` (`RhsKind::Friend`), `typekin-macros/src/duration.rs`
  (`make_rel`), `xscript/rhs_bench/bench.py`; ADR 0008, ADR 0010, ADR 0037, ADR 0047

## Context

Every binary operator with an operand dispatched through its `{Op}Rhs` trait (ADR 0037) behind one blanket impl:

```rust
impl<D: Direction, T> core::ops::Sub<T> for SeqPoint<D> where T: SubRhs<D> { … }
impl<D: Direction> SubRhs<D> for SeqPoint<D>  { type Output = SeqOffset<D>; … }
impl<D: Direction> SubRhs<D> for SeqOffset<D> { type Output = SeqPoint<D>;  … }
```

A `Math` friend's assignment was a blanket too (`impl<T: Math + Seal> SubAssign<T> for W`). On a generic wrapper, a
caller's own `impl Sub<Other<D>> for W<D>` beside them fails with E0119: "downstream crates may implement trait
`SubRhs<_>` for type `Other<_>`", because `D` may be a downstream type. (On a non-generic wrapper rustc rules the
overlap out, since every impl of the hidden trait is local.) A caller could therefore not add one right-hand type to an
operator typekin generates: they had to turn the operator off and write every case by hand. Facets were the only way to
mix right-hand types with different outputs, which matters when deciding whether facets stay.

Comparisons had the same shape: `impl<T: Rel + Seal + Copy> PartialEq<T> for W` and `PartialOrd<T>` over every `Rel`
friend (integral, float, and bitflag value types), and the same over `Rel + Copy` for a duration. A generic wrapper is
its own `Rel` friend, so a caller's `PartialEq<Other<D>>` beside them failed the same way.

## Decision

- Each right-hand type of each slot gets its own `impl Op<R> for W`: the wrapper (`RhsKind::Same`, or a generic
  wrapper's own `Math`/`Bit` friendship), a facet slot's type, and every friend holding the slot's capability
  (`RhsKind::Friend`, in the friends' order). Each forwards to `<R as {Op}Rhs>::op`. Where the slot's output is `Self`
  and its owner has the `assign_*` flag on, each also gets `impl OpAssign<R> for W`.
- The `{Op}Rhs` traits, their impls (a friend's still one blanket over `T: Cap + Seal`, so each body is written once),
  and `checked_op<R: {Op}Rhs>` are unchanged.
- `Output` is the slot's output type, written out. A where-bound on `R: {Op}Rhs` would shadow the `Output` of the
  `{Op}Rhs` impl (rust-lang/rust#152409), so a friend's impls are bounded on `R: [const] Seal` instead, and only where
  the operator is `const`: that keeps them `const` exactly where the friend's `{Op}Rhs` impl is.
- Comparisons follow the same rule: each `Rel` friend `R` gets its own `PartialEq<R>` and `PartialOrd<R>`
  (`impl_rel_friends`, bounded on `R: Seal + Copy`, `[const] Seal` where they are `const`; a duration's `make_rel`,
  bounded on `R: Copy`). Their bodies are short, so they stay in each impl without a trait between.
- A `Rel` friend without `Copy` was accepted before and got no comparisons, since the blanket impl never applied to it.
  Now its impl's `R: Copy` bound fails: rustc reports ``the trait bound `Source: Copy` is not satisfied`` at the
  declaration (ADR 0008 already required `Copy` of `Rel` friends).

## Measurements

Model (plain Rust, rustc 1.102.0-nightly, `--emit=metadata`, median of 5): 200 generic wrappers × 8 binary operators,
each right-hand side with a concrete `{Op}Rhs` impl, blanket against concrete `core::ops` impls. It isolates the impls
and exaggerates them, since real wrappers emit much else besides.

| Right-hand sides per operator | blanket | concrete |
| ----------------------------- | ------: | -------: |
| `Self` + primitive            | 0.403 s |  0.433 s |
| + 1 friend                    | 0.498 s |  0.643 s |
| + 4 friends                   | 0.816 s |  1.362 s |
| + 16 friends                  | 2.122 s |  4.217 s |

The cost per impl grows with the right-hand sides of one operator: rustc checks the impls of one trait for one type
against each other for overlap and selects among them at each use.

Where the time goes (`-Ztime-passes`, one crate of 200 default `#[typekin::integral] pub struct Wn(u32);` before this
change, 4.69 s): `macro_expand_crate` 1.37 s, `type_check_crate` 0.76 s, `MIR_checking` 0.75 s, `coherence_checking`
0.40 s, `generate_crate_metadata` 0.35 s.

Typekin itself (`xscript/rhs_bench/bench.py 200 --runs 3`: N = 200, medians of 3, `.text` of the stripped release
binary, expansion lines non-blank after `expandem --fix`). Before is commit `669e0b1`, after is this change, operators
and comparisons:

| shape     | `check` before | `check` after | `build --release` before | `build --release` after | `.text` B before = after | expansion lines before | expansion lines after |
| --------- | -------------: | ------------: | -----------------------: | ----------------------: | -----------------------: | ---------------------: | --------------------: |
| `default` |         3.67 s |        3.65 s |                   3.86 s |                  3.86 s |                   243891 |                397,606 |               414,606 |
| `friends` |        19.19 s |       19.97 s |                  19.88 s |                 20.81 s |                   243939 |              1,883,006 |             2,072,006 |
| `generic` |         3.88 s |        4.22 s |                   4.07 s |                  4.42 s |                   243891 |                360,806 |               394,806 |

- `default`: `Self` and the own primitive on each operator, the primitive as the one `Rel` friend: +85 expansion lines
  per wrapper (+4.3%), compile time unchanged within noise.
- `friends`: four typekin `Math` friends besides (six right-hand sides): +10% expansion lines, `check` +4%,
  `build --release` +5%.
- `generic`: a generic wrapper, its own `Math` and `Rel` friend besides the primitive: +170 lines per wrapper (+9.4%),
  `check` +9%, `build --release` +9%.
- The binaries are identical in `.text`: every impl is an `#[inline(always)]` forward to the same `{Op}Rhs` body, or the
  comparison the blanket impl held.

Wall times of three runs on one workstation vary by a few percent (an earlier run of the operators alone measured
`default` `check` at 3.69 s); the line counts are exact.

## Accepted cost

The larger expansion and the compile time it costs are accepted: about 85 lines and no measurable compile time for a
default wrapper, up to about 10% more lines and 4–9% more compile time with several `Math` friends or a generic wrapper,
and no runtime cost. In exchange a caller can put their own right-hand type beside the generated operators and
comparisons.

## Consequences

- A caller's own `Op<Other>`, `OpAssign<Other>`, `PartialEq<Other>`, and `PartialOrd<Other>` compile beside the
  generated impls, also on a generic wrapper (`test_integral_generic::caller_operators`): typekin can generate
  `point - point → offset` while the caller writes `point ± offset`.
- A wrong right-hand type is reported as a missing `Op<R>` impl, with rustc's list of the types that have one, instead
  of an unmet `{Op}Rhs` bound.
- Two declared friend types that can unify (`Foo<D>` and `Foo<u8>`) would overlap in the operator impls; their seal
  impls already do.
- The checked-in expansions show the concrete operator impls but still the blanket comparison impls until regenerated:
  `my_duration`, `my_error`, `my_f64`, `my_flag`, `my_friend`, `my_i128`, `my_limit`, `my_lit`, `my_packed`,
  `my_panic_at`, `my_plain`, `my_proven`, `my_refine`, `my_rescale`, `my_rt`, `my_sequence`, `my_storage`, `my_tcp`,
  `my_u16`, `my_u32`, `my_u32_non_const`, `my_u32_stable_const`, `my_unit`, `my_within`.
- A bitflag enum's own bit operators with its root `Bit` friends (`impl<T: FlagBit + FlagSeal> BitAnd<T> for MyFlag`)
  stay one blanket impl: the enum is never generic, so rustc rules out the overlap with a caller's own impl.

## Rejected alternatives

- **Keep the blanket impl.** It blocks the caller's own right-hand types on every generic wrapper.
- **A public `{Op}Rhs` trait the caller implements.** The trait's shape (`Output`, `Value`, the regular and checked
  methods) would become public API, it would need a re-export out of `hide_in`, and on a generic wrapper the caller's
  impl can still overlap the friends' blanket `{Op}Rhs` impl for the same downstream reason.
- **A trait per set of operators ("strata"):** `trait AddRem` with `impl<T: AddRem> Add<T> for W` and
  `impl<T: AddRem> Rem<T> for W`, implemented once per friend. Those are blanket impls: two sets sharing an operator
  (`AddRem`, `AddMul`) collide with each other (E0119 even on a non-generic wrapper), and one blanket alone blocks the
  caller's own impl as before. Sets with no shared operator are one trait per operator: today's `{Op}Rhs`. Rust has no
  trait whose impl provides other trait impls: a supertrait only requires them (E0277 "cannot add `F` to `W`"), and a
  trait alias cannot be implemented (E0404). Neither would reduce the impls rustc checks either.

## Amendment 2026-12-09: facets removed (ADR 0060)

- Facets are gone; slots are the root's alone (`RhsKind::Same`, `RhsKind::Friend`). The facet slot types named above no
  longer exist, and a right-hand type with an output of its own is the caller's hand-written impl.
