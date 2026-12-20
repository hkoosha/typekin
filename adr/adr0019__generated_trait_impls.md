# ADR 0019: Standard traits and generated method contracts

- Status: Accepted

## Context

A wrapper's stored bits can differ from the value it denotes. Deriving every trait can order encoded values, add bounds
on unrelated marker parameters or bypass validation. Writing every impl by hand can lose Rust's structural pattern
matching and introduce unnecessary work.

## Decision

### Value semantics

Numeric wrappers are always `Copy` and `Clone`, without requiring either trait on marker parameters. Reading a number
through a shared reference, comparing a friend and copying the fields of a packed value all rely on this contract.
Wrappers are transparent over their storage, which need not be the declared primitive (ADR 0012). Offer `AsRef` only
when the representation can lend an actual reference to the logical value.

Compare and hash the logical value. Prefer Rust's derives for same-type comparisons wherever they express that contract
without extra bounds. In particular, a derived `PartialEq` lets a constant serve as a pattern. Derive ordering only if
storage preserves order: a reversible niche encoding can preserve equality without preserving order. Write comparisons
explicitly for generic markers or a field that lacks the necessary traits. Do not also generate a friend comparison for
a pair covered by a derive. Float totality and hashing obey ADR 0004.

Prefer the standard `PartialOrd` defaults. Where they add measurable work over a primitive comparison, implement the
relational methods directly. Apply the same criterion to comparisons with friends.

`Debug` identifies the type as well as the value, as in `Port(80)`. Use `Display` for user-facing notation: text
naturally displays its contents, whereas a number has no universal domain-specific spelling. Bitflag display uses the
parseable flag names and preserves unknown bits (ADR 0028). Numeric formats use the raw value.

### Range iteration

Request `core::iter::Step` explicitly with the `step` overlay and `with = nightly`, independently of constness (ADR
0010). Require a linear integer type with a single accepted interval at every pointer width and no opaque callbacks.
Then every unit step between two accepted values is legal and the primitive distance is exact.

Checked steps return `None` outside the interval. For a bounded domain, overflowing steps stop at the endpoint and set
the overflow flag on crossing it, including on primitive overflow. This keeps repeated unit steps and a single combined
step consistent. Ordinary forward and backward steps follow the selected arithmetic and validate their results. With
`checked`, reject a potentially failing step: the trait fixes its output to `Self`. Saturating steps and unvalidated
wrapping steps have no failure to report.

### Diagnostics and cost

Favor inlining for value operations. Propagate `#[track_caller]` through potential panic paths when it can identify the
caller. For iterator folds it would point into the standard library instead. A proof's internal debug assertion is not
an ordinary failure. Mark value-returning inherent functions `#[must_use]` unless the return type already carries that
obligation. Trait methods follow the trait's contract.

## Evidence

In optimized assembly comparisons on x86-64, i686, AArch64 and ARMv7, integer comparisons through `partial_cmp` matched
direct comparisons. For float `>=` at optimization levels `1` and `s`, the default used eight instructions compared with
three for the primitive on AArch64, and eleven compared with five on ARMv7. The difference also occurred at `z`.
Explicit comparisons matched primitive code on all four targets (ADR 0040).

## Rejected alternatives

- **Implement all comparisons through a generic friend bound.** Even a correct manual `PartialEq` loses structural
  pattern matching. Conversely, deriving on generic wrappers can require equality of the markers.
- **Write every relational method on every target.** This precludes derives on targets where the default methods already
  match primitive code.
- **Optional numeric `Copy` and `Clone`.** Generated reads, comparisons and packed values rely on these traits.
- **Print only the raw value.** This hides distinctions between wrappers in diagnostics and loses named flags in
  display. Callers can format `raw()` directly.
- **Infer `Step` from nightly permission or restrict it to unvalidated types.** The former silently imposes an unstable
  trait on unrelated declarations. The latter excludes intervals that satisfy the successor laws. The trait's default
  panicking steps also fail to express wrapping or saturating arithmetic.
- **Decide diagnostic attributes method by method.** A single unmarked forwarding call can hide the caller's location,
  and duplicating `must_use` on a `Result` produces a redundant lint.

## Consequences

Two wrappers with the same logical comparison can differ in whether constants work as patterns. Marker types need no
numeric traits. Range iteration is a stronger contract than a counter's ability to attempt one step: a counter may stop
at a hole, but an iterable interval cannot contain one.
