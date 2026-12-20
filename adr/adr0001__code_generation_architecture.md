# ADR 0001: Code-generation architecture

- Status: Accepted

## Context

A type declaration determines more than a struct and its methods. It determines what counts as a valid value, what other
types can assume about it, and which Rust programs compile against it. If constructors, operators and shared traits each
interpret the declaration for themselves, they can disagree about the same value. An incorrect disagreement can
invalidate a proof used for safe construction.

## Decision

Give each decision one owner. Share the reasoning behind generated code, even when the most efficient Rust code has to
repeat a computation.

### Separate expansion, proofs and shared behavior

Consumers depend on `typekin`, a facade. The procedural macro interprets declarations and generates the parts that
depend on the type. A proc-macro crate cannot also export the ordinary Rust types its expansions need. The facade
therefore exposes two distinct contracts:

- `typekin::proof` supplies the common vocabulary for publishing domains and checking claims across types. The macro and
  the generated constant checks use the same proof engines (ADR 0026).
- `typekin::facet` supplies shared, statically dispatched behavior (ADR 0038). It is the default, but a declaration can
  opt out of sharing without losing the ability to reason about other types (ADR 0041).

### Resolve once, then emit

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

### Keep the caller's namespace usable

Emit the annotated item first in its scope, then the support code in deterministic order. Only the item-first rule is
part of the ordering contract. Isolate generated names from caller names (ADR 0013). Put private helpers on a separate,
stateless carrier with the wrapper's generic parameters. A private inherent method on the wrapper would still collide
with a method the caller defines elsewhere in the crate.

## Evidence

Sharing a validation rule does not imply calling one function everywhere. In optimized assembly comparisons, routing
even small conditions through a boolean helper increased one integer validation from 9 to 11 instructions and a parsing
path from 15 to 17. Repeating small conditions on runtime paths avoids that cost. Large expressions and checks used only
for proofs or debugging benefit from sharing the emitted body. The criterion is the cost to the consumer, not the number
of lines in the generator (ADR 0040).

## Rejected alternatives

- **A second language for describing generated Rust.** Modeling Rust syntax again adds an interpreter between each
  decision and its output. Ordinary Rust templates need only the data that actually varies.
- **Independent lists, string tests and handwritten implementations for each output.** These let an operation exist in
  one form but disappear from another, or acquire different validation rules in different modes.
- **One universal generator.** Forcing numeric domains, text edits and protocol declarations into the same model hides
  their distinct ownership and validation rules. Shared code must express a shared decision.
- **A flat collection of unrelated emitters or a macro for each repetitive pattern.** Neither gives the family a clear
  place to resolve interactions before emitting code.
- **Reserve every generated name, or expose helpers through the wrapper.** Prefixes alone do not prevent capture. Free
  helpers lose the wrapper's generic context; private traits add resolution constraints. A universal hidden handle for
  other expansions also occupies the caller's namespace and makes an internal representation public.
- **Freeze every token and its position.** A deterministic expansion is useful to inspect, but incidental ordering must
  not constrain changes that preserve the generated API.

## Consequences

A new operation has one meaning even when it has several implementations. Reviewing it requires checking the generated
contract, including diagnostics, layout, constness and cost, rather than only the generator's source. The common proof
interface must remain usable independently of changes to the optional behavior traits.
