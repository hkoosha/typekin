# ADR 0001: Code-generation architecture

- Status: Accepted

## Context

A declaration determines which values are valid, which properties other types can assume and which operations are
available to callers. If constructors, operators and shared traits interpret the same declaration independently, their
validation rules can diverge. A proof based on one interpretation may then be invalid for values admitted by another.

## Decision

Define each generation rule in one place. Multiple generated implementations may use the same rule when sharing the
emitted code would increase runtime cost.

### Crate responsibilities

Consumers depend on `typekin`, a facade. The procedural macro interprets declarations and generates the parts that
depend on the type. A proc-macro crate cannot also export the ordinary Rust types its expansions need. The facade
therefore exposes two distinct contracts:

- `typekin::proof` supplies the common vocabulary for publishing domains and checking claims across types. The macro and
  the generated constant checks use the same proof engines (ADR 0026).
- `typekin::facet` supplies shared, statically dispatched behavior (ADR 0038). It is the default, but a declaration can
  opt out of sharing without losing the ability to reason about other types (ADR 0041).

### Configuration resolution and emission

Each family owns its syntax and semantics. It parses the item and configuration, resolves defaults and conflicts, and
emits Rust from that resolved description. Shared machinery serves the families without depending on any one of them.
For instance, integers and text share the rule that construction must preserve the invariant, not a grammar for what
constitutes a valid value.

Represent recurring choices as typed data with one definition of their names, properties and order. Resolve spelling at
the input boundary. Preserve the caller's syntax and source locations for paths, types and diagnostics. Reject unknown,
duplicated or contradictory settings and keys the declaration cannot use. Point at the offending input. A supported
compiler baseline is meaningful even if this particular type gains no constant calls from it (ADR 0010).

Generate related forms from the same operation decision (ADR 0020). A path that constructs a wrapper must either
validate its candidate or establish why validation cannot fail. Only the storage policy decides how to encode or read
the result (ADR 0012). These rules apply equally to a named constructor and to an implicit ingress such as parsing.

### Generated names and item order

Emit the annotated item first in its scope, then the support code in deterministic order. Only the item-first rule is
part of the ordering contract. Isolate generated names from caller names (ADR 0013). Put private helpers on a separate,
stateless carrier with the wrapper's generic parameters. A private inherent method on the wrapper would still collide
with a method the caller defines elsewhere in the crate.

## Evidence

In optimized assembly comparisons, routing small conditions through a boolean helper increased one integer validation
from 9 to 11 instructions and a parsing path from 15 to 17. The generator therefore repeats small conditions on runtime
paths. Sharing the emitted body of large expressions and checks used only for proofs or debugging reduces expansion size
without introducing a helper call on those measured paths (ADR 0040).

## Rejected alternatives

- **A second language for describing generated Rust.** Modeling Rust syntax again adds an interpreter between each
  decision and its output. Ordinary Rust templates need only the data that actually varies.
- **Independent lists, string tests and handwritten implementations for each output.** These let an operation exist in
  one form but disappear from another, or acquire different validation rules in different modes.
- **One universal generator.** Numeric domains, text edits and protocol declarations have different ownership and
  validation requirements. A common model would still need family-specific rules for these differences.
- **A flat collection of unrelated emitters or a macro for each repetitive pattern.** Neither gives the family a clear
  place to resolve interactions before emitting code.
- **Reserve every generated name, or expose helpers through the wrapper.** Prefixes alone do not prevent capture. Free
  helpers lose the wrapper's generic context; private traits add resolution constraints. A universal hidden handle for
  other expansions also occupies the caller's namespace and makes an internal representation public.
- **Freeze every token and its position.** A deterministic expansion is useful to inspect, but incidental ordering must
  not constrain changes that preserve the generated API.

## Consequences

Review each implementation of an operation for consistency in diagnostics, layout, constness and cost. The common proof
interface must remain usable independently of changes to the optional behavior traits.
