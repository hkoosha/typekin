# ADR 0041: Choose expansion mode per declaration

- Status: Accepted

## Context

Sharing behavior through facet traits (ADR 0038) reduces repeated type checking. A compiler that supports an inherent
`const fn` may not support the equivalent trait call. Libraries that omit the facet dependency also need to exchange
values and proofs with libraries that use it. The expansion strategy must be independent of the build machine and Cargo
feature resolution.

## Decision

Use shared traits by default. Placement depends on whether the declaration uses external implementations and which
constant calls its selected compiler baseline permits (ADR 0010). All stable milestones use the same placement rules.

| Mode           | Selection                         | Placement rule                                |
| -------------- | --------------------------------- | --------------------------------------------- |
| Facet, stable  | Facets unless `konst = nightly`   | Preserve the constant calls available inline. |
| Facet, nightly | Facets and `konst = nightly`      | Allow unstable const traits for sharing.      |
| Inline         | `without = external` at any level | Generate behavior without `typekin-facet`.    |

The stable facet mode covers the default, `none` and all stable levels. Keep an operation inherent when its constant use
would otherwise be lost. A newer Rust version may permit a constant trait call without imposing that requirement on
declarations targeting older compilers. Opting into unstable facilities with `with = nightly` does not select nightly
constness. Where the wrapper's semantics require a specific implementation, keep it specific regardless of mode.

**Dependency selection.** The facade enables `facet` by default. Nightly facet declarations require `facet_nightly`. A
crate with only inline declarations can disable default features. Missing dependencies cause a build error. Enabling a
feature elsewhere in the dependency graph cannot change the expansion mode of a declaration.

**Proof interoperability.** All three modes use `typekin::proof` to publish domains and evaluate proof obligations (ADR
0026). The target uses the same trust and validation rules regardless of the source's expansion mode.

## Evidence

The gate M comparison used `xscript/macro_cost_bench.py` and `xscript/facet_bench.py` with dependencies warm and
incremental compilation disabled. With stable constant methods retained, the facet form had smaller expansions and lower
expansion and check times in all nine measured workloads. For 100 integer declarations, the best of three checks took
1.79 seconds inline and 1.26 seconds with facets. For 100 text declarations the difference was 0.03 seconds. The results
vary by workload and do not establish runtime cost (ADR 0040).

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
