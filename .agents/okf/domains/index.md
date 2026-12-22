# Domains

Read the affected contracts, not the entire tree. Source paths beginning with `src/` refer to `typekin-macro/` unless a different crate is named. For changes use the [generated API recipe](../recipes/generated-api.md) and applicable [policies](../governance/index.md).

## Workspace and shared contracts

- [Project boundaries](project.md) — Start here for crate ownership, entry points and a worked text validation example.
- [Macro sources](sources.md) — Find the parser, emitter, shared table, proof engine or consumer test.
- [Typekin type invariants](backed-types.md) — Shape, ownership, validation, raw access, Default and Serde.
- [Hiding and literal macros](hiding.md) — Path anchoring, carriers, public exports and compile-time literal validation.
- [Friends and comparisons](friends.md) — Declaration syntax, capabilities, consuming conversion and comparison impls.
- [Constness and nightly features](constness.md) — Compiler milestones, validation, float math, nightly items and Step.
- [Expansion modes and facet traits](facets.md) — Stable facet, nightly facet and inline placement, dispatch and per-family overrides.

## Integral and float

Start with the affected operation. Integer and float declarations share configuration, operators and conversion machinery. For `float` and floating `point` check float membership, API restrictions, math provider and exact widening.

- [Numeric domains](numeric-domains.md) — Integer sets, refinement, float membership and published extremes.
- [Numeric methods and conversions](numeric-api.md) — Float restrictions, casts, losslessness, grouped forwards and bit access.
- [Integral overlays](overlays.md) — Layer resolution, arithmetic, counter, clamping, limit and checked behavior.
- [Operator generation](operators.md) — Slots, assignments, produce, computation, construction and placement.
- [Integer storage and layout](storage.md) — Representation choice, niches, raw borrowing and generated layout documentation.
- [Closure proofs](closure.md) — Soundness, evidence, budgets, enumeration and structural shortcuts.
- [Published domains and friend proofs](within.md) — Within, exact widening, Rescale and implied validation across typekin types.

## Other macro families

- [Text](text.md) — Supported owners, consuming edits and validation of text values.
- [Bitflag](bitflag.md) — Enum and value types, validation, masks, iterators and the text grammar.
- [Packed records](packed.md) — Typed windows, fit proofs, canonical bits, getters, setters and nonzero storage.
- [Marker trees](tree.md) — Standalone and embedded trees, bounds, visibility and associated types.
