# ADR 0041: Choose expansion mode per declaration

- Status: Accepted

## Context

Sharing behavior through facet traits (ADR 0038) reduces how much Rust each declaration asks the compiler to check. But
a compiler that supports an inherent `const fn` need not support the equivalent trait call. A library may also need
wrappers without the facet dependency while exchanging values and proofs with libraries that use it. Neither the build
machine nor Cargo's feature resolution should choose a declaration's expansion strategy.

## Decision

Use shared traits by default. Placement depends on whether the declaration uses external implementations and which
constant calls its selected compiler baseline permits (ADR 0010). A new stable milestone is not a new expansion mode.

| Mode           | Selection                         | Placement rule                                          |
| -------------- | --------------------------------- | ------------------------------------------------------- |
| Facet, stable  | Facets unless `konst = nightly`   | Share where the selected level loses no constant calls. |
| Facet, nightly | Facets and `konst = nightly`      | Allow unstable const traits for sharing.                |
| Inline         | `without = external` at any level | Generate behavior without `typekin-facet`.              |

The stable facet mode covers the default, every stable milestone, `read` and `none`. Keep an operation inherent when its
constant use would otherwise be lost. A newer baseline may permit a constant trait call without imposing that
requirement on declarations targeting older compilers. Opting into unstable facilities with `with = nightly` does not
select nightly constness. Where the wrapper's semantics require a specific implementation, keep it specific regardless
of mode.

**Cargo features provide dependencies, not policy.** The facade enables `facet` by default. Nightly facet declarations
need `facet_nightly`. A crate with only inline declarations can disable default features. A missing dependency is a
build error, not permission to silently choose a different expansion. Conversely, another crate enabling a feature
cannot switch an inline declaration to shared behavior.

**Proofs cross modes.** All three use `typekin::proof` to publish domains and evaluate proof obligations (ADR 0026). A
target need not know how its source implements its methods. The choice of expansion mode grants no additional trust in a
source and removes no validation requirement.

## Evidence

The compile-cost comparison (gate M) uses `xscript/macro_cost_bench.py` and `xscript/facet_bench.py` to compare explicit
inline and facet declarations with dependencies warm and incremental compilation disabled. With stable constant methods
retained, the facet form reduced expansion size, expansion time and check time in all nine measured workloads. For 100
integer declarations, the best of three checks took 1.79 seconds inline and 1.26 seconds with facets. For 100 text
declarations the difference was only 0.03 seconds. These measurements support a default, not a speed guarantee for an
individual crate. Runtime cost is a separate question (ADR 0040).

## Rejected alternatives

- **Choose the mode from Cargo features or the compiler channel.** Feature unification or changing the build machine
  could change method resolution and constant evaluation in a library that made no such choice.
- **Introduce a separate mode key.** It would duplicate the external and constness settings and require rules for
  conflicting requests.
- **Make inline mean no shared dependencies at all.** Dropping proof support would prevent otherwise compatible types
  from participating in the same proof. Embedding the engines in each declaration would duplicate their cost.
- **Choose one placement for every toolchain.** Moving all methods to ordinary traits loses stable constant calls;
  keeping all of them inherent forgoes sharing even when const traits can express the contract.

## Consequences

Types from all three modes can coexist in one dependency graph. `use typekin::prelude::*;` brings the domain traits and
available extension methods into scope. Operator syntax needs no such import. Changing a declaration's mode can change
the imports and trait bounds a caller needs even when the operation computes exactly the same result.
