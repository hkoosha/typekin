# ADR 0038: Share behavior through facet traits

- Status: Accepted

## Context

Wrappers with different storage, validation and friend permissions can perform the same operation on their raw values.
Generating a separate implementation for each wrapper repeats compiler work. Inherent methods alone also give generic
callers no common trait bound for the operation. Shared implementations must preserve each wrapper's semantics and meet
the optimized code comparison criteria in ADR 0040.

## Decision

Use public, statically dispatched traits in `typekin::facet` for behavior shared across declarations. This is the
default expansion strategy. ADR 0041 defines when a declaration uses those traits and when a method stays inherent.

### Capability traits and construction

A base trait, `Typekin`, describes the raw value, the construction error, how to read a value and how to attempt
construction. It also supplies static failure messages (ADR 0007). The wrapper owns these decisions. A shared method
that produces a wrapper goes through the same validation as an ordinary constructor. Infallible construction requires a
separate capability; implementing the base trait does not grant it.

Group methods by the capabilities generic callers require (ADR 0022). For example, reading text as `&str` does not
require owning a `String`, whereas editing it does. Give independently selectable capabilities, such as lossless
conversion to a particular primitive, separate bounds. Document each requirement as a public trait item.

Trait boundaries follow capabilities, not Rust versions. If a compiler baseline permits a constant call that the shared
trait cannot express, preserve that call on the wrapper rather than splitting the public capability by compiler version
(ADR 0010, ADR 0041).

Generate the shared and local forms from the same operation definitions. A wrapper selects compatible defaults as a
group at compile time. A type-specific implementation takes precedence where storage, validation, a proof or a cost
guarantee changes the body. The choices must be disjoint under Rust's coherence rules; no runtime flag or dynamic
dispatch selects an implementation.

### Operator eligibility and validation

Share the computation of an operator separately from permission to use it. The arithmetic, treatment of failure and
production of the output can vary independently (ADR 0020). Ordinary arithmetic must follow the consumer's overflow
settings, not those used to build the facet crate (ADR 0009).

Each friend protocol has a target-specific type token. Another crate cannot name that token in an implementation, but a
downstream type can implement a public protocol generically for every token and reach a default method. Operator syntax
requires separate local eligibility. Default construction validates the candidate. A proof justifies omitting checks
only for the operands it covers (ADR 0024, ADR 0026).

## Evidence

`xscript/facet_bench.py` compares the same declarations with and without sharing. In the 200-wrapper integer workload,
the median warm `cargo check` time was 2.84 seconds inline and 2.10 seconds with shared forwards, conversions and
counter operations. The executable code sections had the same size. Per-operation comparisons require separate assembly
measurements (ADR 0040).

An overflow experiment with opposite settings in the two crates distinguishes two otherwise equivalent-looking
implementations. A concrete primitive addition in the shared crate follows that crate's settings even when inlined.
Dispatch through Rust's operator trait preserves the consumer's setting.

## Rejected alternatives

- **Opt-in sharing with inline expansion by default.** The default would repeat type checking for each wrapper. Sharing
  all methods unconditionally would prevent constant calls where the corresponding trait method is non-const.
- **Hide validation behind an undocumented construction or panic hook.** A public trait bound is a contract for generic
  callers. It must not offer a second way to construct a value that bypasses the declaration.
- **One trait per overlay, or expose every method supported by the raw type.** The resolved capabilities can differ from
  either set. Neither describes what a caller may actually do.
- **One empty implementation per default, or a marker trait for each common combination.** The former repeats work per
  type; the latter creates overlapping blanket implementations and a second scheme for uncommon combinations.
- **Open dispatch with no target token, or blanket proof overrides.** Rust permits implementations involving a
  downstream local type. A shared body must not extend the operands of a type-specific proof.
- **Put proof engines and a separate `Bounded` interface in the facet crate, or emit copies into inline targets.**
  Proofs would depend on behavior-trait versions or be compiled repeatedly. Domain facts, including extremes, belong to
  the common proof interface (ADR 0023, ADR 0026).
- **Maintain a parallel handwritten trait library.** A separate catalogue of methods can drift from the definitions used
  to generate local implementations.

## Consequences

Generic code can require a capability without specifying the wrapper's storage or validation. The shared traits form
part of the public API, and method lookup requires the corresponding traits in scope. Shared and local implementations
must agree on behavior. Claims about optimized cost require comparison with equivalent primitive code (ADR 0040).
