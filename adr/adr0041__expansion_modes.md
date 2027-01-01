# ADR 0041: Every type shares its behavior, except where a constant call needs its own

- Status: Accepted

## Context

Sharing behavior through facet traits reduces repeated type checking (ADR 0038). Rust can permit a constant call to an
inherent method before it permits the equivalent trait call. Moving that method into a trait would reduce compilation
work at the cost of breaking a caller's constant expression.

A second constraint comes from composition. Two libraries can choose different compiler baselines, yet a type from one
can still be a valid input to a proof in the other.

## Decision

### Stable constant calls set the boundary for sharing

Consider a consumer that uses a method of a typekin type in the initializer of a constant. A shared implementation that
returns the same value at runtime is not a substitute if the initializer stops compiling. Conversely, keeping every
operation inherent because one is constant would duplicate all the other bodies for no corresponding benefit. The unit
of that decision is the operation, not the whole type.

Every declaration therefore uses the shared traits, in one of two modes. In the default **stable** mode, shared traits
provide behavior except where doing so would lose a constant call: such a method stays inherent, with its body in the
consuming crate. As typekin's minimum Rust version gains support for individual constant operations, the set of calls
that need inherent implementations can change without changing the meaning of the mode (ADR 0010).

The **nightly** mode takes advantage of const trait calls, whose availability removes the obstacle to sharing. It
applies to a declaration with `konst = true` when the Cargo feature `nightly` permits const traits. With `konst = false`
there is no constant call to take advantage of, so the declaration stays in the stable mode.

### Which choices a dependency graph may make

Cargo unifies the features that the crates of a build request. A feature that decided whether a type shares its behavior
would let an application change a library: an inherent method could become a trait method without the library having
imported the trait, and code that builds by itself would stop compiling. The shared traits are therefore always there,
and no feature selects them. For the same reason the common prelude is selective: bringing a consuming `raw(self)` into
method lookup can make a call on an owned text move the value instead of borrowing it through `raw(&self)`.

The `nightly` feature is an exception, and it has exactly that cost. One crate enabling it moves every `konst = true`
declaration of the build to the nightly mode, where more methods come from traits and the declaring crate needs Rust's
feature gates. The facet library leaves little choice: its traits are either const or not, for the whole build. A level
on each declaration would protect a library only from a feature that its own nightly declarations need anyway, and a
nightly build is a decision about the whole graph (ADR 0010). A library that must not change uses `konst = false`.

Two libraries in different modes still need a common language for a proof. A target accepting a source from the other
library needs its domain, not its methods. Both modes share the proof interface (ADR 0026); its constant evaluation does
not put a runtime behavior library in the executable.

## Evidence

The case for sharing depends on what remains **after** preserving stable calls and sharing proof code. A measurement
that moved every method into a trait, or charged the unshared side for a copy of the proof engines per type, would
answer a different question.

Compared with types that carry all of their own methods (`5df8dc1:xscript/facet_bench.py`), the stable mode had smaller
expansions and lower expansion and check times in all nine workloads. For 100 integer declarations the expansion fell
from 7.42 to 4.83 MB and the best of three warm checks from 1.793 to 1.255 seconds. For 100 text declarations the times
were 0.572 and 0.539 seconds. Even the workload of 100 `Within` declarations improved from 2.540 to 2.268 seconds. These
results support sharing across several workloads, not a uniform speedup or a claim about runtime cost.

## Rejected alternatives

- **An inline mode, in which a type carries all of its own methods and needs no facet library.** A library could avoid
  one dependency and keep every method inherent. In return every operator, conversion, friend protocol and iterator
  would exist twice in the generator, and each needs tests in both forms. That is not worth a dependency without runtime
  cost.
- **Selection of sharing by a Cargo feature.** Another library's feature request could change method resolution in a
  declaration that did not opt in.
- **No mode selected by a feature, const sharing included.** Each declaration then writes its own nightly level. That
  keeps its method lookup independent of the graph, at the price of a third constness value on every declaration and a
  feature that has to be enabled beside it.
- **Selection by compiler channel.** A toolchain change alone could change method resolution.
- **A mode key.** It would duplicate the constness choice and introduce contradictory settings.
- **One placement for every compiler.** It either loses constant calls on stable or prevents sharing where const traits
  suffice.

## Consequences

Types from both modes can participate in the same proof. Their method lookup is not interchangeable: a caller may need
an extension trait in scope for a method that is inherent in the other mode. Operator syntax does not have that import
requirement.
