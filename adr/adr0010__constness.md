# ADR 0010: Constness follows the compiler, and a declaration can opt out

- Status: Accepted

## Context

A Rust release can make an integer operation and a text operation usable in constants while leaving closely related
operations unavailable. What stabilizes together says nothing about which methods a library wants to guarantee as
`const`. It does matter to a crate that has to compile on a particular version of Rust.

There is also a cost to making more operations constant. A generated function that calls a validator in a constant
context requires a const-callable validator. Inferring constness from the compiler running the build could turn a
working declaration into a compilation error on a newer toolchain.

## Decision

### One choice for the whole declaration

A constant constructor is useful only if everything on its path can run in a constant. For a validated counter that path
includes user code. The same validator may be reached through a step as well as through construction. Making just one
constructor non-constant does not relieve the validator of its obligations if a constant step still calls it.
Conversely, a read of an existing counter can be constant without invoking the validator at all.

This makes a set of independently configurable switches a poor description of what compiles. A caller would need to know
the internal call graph to predict which combinations do. The macro cannot infer the answer by inspecting a callback
either: it sees a path, not the definition Rust will resolve. Silently dropping constness on that basis would move an
error from the declaration to some other crate's constant expression.

The one question only the author can answer is whether the code the type calls can run in a constant. It has two
answers, and they cover the whole declaration, including embedded types. Yes is the default: most declarations call no
runtime function, and a type that turns out not to be usable in a constant is a surprise for its users.

That makes constness one more thing that a type has or doesn't have, like formatting or equality. So it is an overlay
that is on by default, `konst`, and `without = konst` removes it (ADR 0014, ADR 0022). A feature usually adds a group of
traits, and this one instead changes how the others are written. The author doesn't need to care about that: the
question is the same yes or no, asked in the same place.

On an embedded bitflag value the name is an error. The enum and its value type share their constants, so the enum's
answer covers both, and two places for one answer could disagree.

### How much is constant depends on the build

With `konst`, every call is constant that typekin's minimum Rust version can evaluate in a constant. That minimum
is already a requirement of every build that contains typekin, so an older baseline would protect nobody. The set grows
only when typekin raises its minimum, never because a newer compiler happens to run.

Constant traits and operators exist only on a nightly compiler. The Cargo feature `nightly` of `typekin` permits them,
together with everything else only such a compiler has: the `step` overlay (ADR 0014), pattern storage (ADR 0012) and
`core`'s float math. The compiler belongs to the build, not to a declaration. Under the feature a declaration asks for
an unstable facility by naming it, and for constant traits by keeping `konst`.

The feature is the build's, and so is its cost. Cargo unifies features over the dependency graph: when one crate enables
`typekin/nightly`, every `konst` type of the build gets constant traits. Each crate declaring one then needs Rust's
feature gates, and a type with a callback or parser that stable Rust called only at run time needs `without = konst`. A
published library should therefore leave the feature to the application. This is acceptable because a nightly build is a
deliberate choice for the whole graph, and because one switch replaces a level on every declaration and a second
permission beside it.

### What the choice does not select

A named flag is already offered as a constant. Deferring its validation to run time would leave callers able to obtain
an invalid value simply by naming it. Likewise, a proof used to justify unchecked construction cannot become a run-time
promise merely because the caller wants no constant methods.

`without = konst` opts out of configurable constness. It does not waive compile-time obligations such as proofs or
validation of named flags. Nor does it give up unstable facilities unrelated to constness: a range can iterate through
`Step` even where the validator cannot run in a constant.

## Rejected alternatives

- **One switch per operation or group.** Per-feature `konst_*` flags turn compiler compatibility into a second method
  selection system.
- **Levels named after Rust releases, such as `stable_1_97`.** They let a declaration fix its constant calls while
  typekin's minimum rises. But a release below that minimum cannot run the build, so the pin lowers no requirement. What
  remains is a way to avoid particular callbacks, with arbitrary groups determined by Rust's release schedule, and each
  level multiplies the combinations to test and explain.
- **Nightly constness chosen per declaration, with a separate flag for other unstable facilities.** A type may need one
  without the other, and no other crate can change its choice. But a declaration cannot use either without a nightly
  compiler and the feature of the facet crate, so the same decision is written three times. `without = konst` and the
  name of the facility still separate the two.
- **A `read` level.** A read need not be free of validation. Extracting a packed field, for example, can run its type's
  validator (ADR 0029). Exempting user code would define a different axis from compiler compatibility.
- **A key of its own, `konst = true | false`.** It is a second way to say on and off, beside `overlay` and `without`,
  for a question of the same kind (ADR 0997).
- **Constness only on request, with `konst` off by default.** Almost every type would have to name it. The author of a
  type that doesn't would learn about it from a user who needs a constant.
- **Detection of the compiler channel.** The same declaration would need feature gates, or a constant callback, merely
  because it was built with another toolchain.

## Consequences

The declaring crate supplies the required feature gates and callbacks. Rust rejects an invalid constant call; typekin
does not silently weaken the declaration. Removing `konst` to accommodate a runtime callback also gives up configurable
constant reads. Raising typekin's minimum Rust version can add constant calls, and with them requirements on callbacks.
Sharing implementations does not reduce the constant calls available on stable (ADR 0041).
