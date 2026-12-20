# ADR 0038: Share behavior through facet traits

- Status: Accepted

## Context

Two wrappers can have different storage, validation and friend permissions yet implement the same operation on their raw
values. Generating the entire implementation for each wrapper makes the compiler check the same logic repeatedly. It
also gives generic callers no common way to require that operation. Sharing is useful only if it preserves the wrappers'
different contracts and costs nothing at the point of use.

## Decision

Use public, statically dispatched traits in `typekin::facet` for behavior shared across declarations. This is the
default expansion strategy. ADR 0041 defines when a declaration uses those traits and when a method stays inherent.

### Share capabilities, not representations

A base trait, `Typekin`, describes the raw value, the construction error, how to read a value and how to attempt
construction. It also supplies static failure messages (ADR 0007). The wrapper owns these decisions. A shared method
that produces a wrapper goes through the same validation as an ordinary constructor. Infallible construction requires a
separate capability; implementing the base trait does not grant it.

Group methods by what generic code can require together (ADR 0022). For example, reading a text as `&str` does not
require owning a `String`, and editing one does. Express capabilities that vary independently, such as lossless
conversion to a particular primitive, independently. All requirements on an implementation are documented trait items,
not private hooks that happen to be callable.

The boundaries of a trait do not follow Rust's stabilization calendar. If a compiler baseline permits a constant call
that the shared trait cannot express, preserve that call on the wrapper rather than splitting the public capability by
release date (ADR 0010, ADR 0041).

Generate the shared and local forms from the same operation definitions. A wrapper selects compatible defaults as a
group at compile time. A type-specific implementation takes precedence where storage, validation, a proof or a cost
guarantee changes the body. The choices must be disjoint under Rust's coherence rules; no runtime flag or dynamic
dispatch selects an implementation.

### Keep authority with the declaring type

Share the computation of an operator separately from permission to use it. The arithmetic, treatment of failure and
production of the output can vary independently (ADR 0020). Ordinary arithmetic must follow the consumer's overflow
settings, not those used to build the facet crate (ADR 0009).

Scope each friend protocol to its target using a type token that outside code cannot name. This prevents another crate
from naming that exact protocol in a new implementation. It is **not** a proof of trust: a downstream type can implement
a public protocol generically for every token and reach a default method. That does not grant operator syntax, which
requires local eligibility, or a shortcut around validation. An implementation that relies on a proof applies only to
the operands covered by that proof (ADR 0024, ADR 0026).

## Evidence

The comparison in `xscript/facet_bench.py` measures the cost of compiling and using the same declarations with and
without sharing. In a 200-wrapper integer workload, sharing forwards, conversions and counter operations reduced a warm
check from 2.84 to 2.10 seconds with the same executable code size. Code size alone cannot establish erasure; paired
assembly comparisons test the operations themselves (ADR 0040).

An overflow experiment with opposite settings in the two crates distinguishes two otherwise equivalent-looking
implementations. A concrete primitive addition in the shared crate follows that crate's settings even when inlined.
Dispatch through Rust's operator trait preserves the consumer's setting.

## Rejected alternatives

- **Opt-in sharing with inline expansion by default.** This makes every consumer pay for repeated code unless it knows
  to opt in. Conversely, moving stable constant functions into non-const traits would make sharing a loss of API.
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

Generic code can state the operations it requires without knowing a wrapper's storage or validation. The shared traits
are public API, and callers need the relevant traits in scope. The generator still owns type-specific code and must
demonstrate that sharing preserves behavior and optimized cost.
