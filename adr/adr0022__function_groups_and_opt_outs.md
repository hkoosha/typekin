# ADR 0022: Function groups and opt-outs

- Status: Accepted

## Context

A caller may want a different `count_ones` while retaining the rest of a number's bit operations. An inherent method can
be omitted individually, but a shared trait supplies all its methods together. Even where omission is possible, removing
a name can change what another method calls.

## Decision

### What can vary independently

`count_ones` can be inherent in one constness mode and come from a shared trait in the other (ADR 0041). If it were
individually removable only when inherent, a change of mode could make a configuration impossible to express. Splitting
every trait into one-method traits would instead expose that implementation choice to all generic callers. Neither
outcome helps a caller who wants a coherent set of bit operations.

The smallest part that can be left out is therefore one trait or one group of methods, independent of whether the
methods are inherent or shared. Parts are divided by purpose, not by compiler version. A trait and its named
conveniences belong together: `into` covers both destination-side `From` and the corresponding `into_*` methods. Related
constants and checked counterparts belong to their operation. An operator is one part with all of its right-hand sides,
and its assignment goes with it, because `a += b` is defined as `a = a + b`. Compiler compatibility cuts across these
parts (ADR 0010).

Overlays add whole groups (ADR 0014), and `without` removes a group or a single part. Both directions are needed, and
they have different sizes: an author adds what belongs together, but removes the one implementation that they want to
write themselves. `without` applies after all overlays, wherever it is written. What it removes stays removed, so no
order has to be known to see that a part is missing.

The boundary also matters inside generated code. In one text expansion, removing the inherent `as_str` did not simply
leave `Deref` with a missing method. Rust resolved the call through dereferencing to the unstable `str::as_str`. With
that feature available, the attempt to dereference a typekin type would call itself. Successful method resolution is not
evidence that an optional method is safe to depend on.

**Generated code therefore never calls a part that can be removed.** It reads the field or the guaranteed raw access,
and calls the primitive or a private helper. A removed part can then leave a hole that the compiler reports, but it
cannot change what the rest does. That is what makes it safe to leave the next question to the compiler.

Optional groups are independent of the contracts that make the type usable by other types. Construction, observation,
representation and required copying are not individual opt-outs. Neither is a protocol obligation implied by a friend
grant. An operation cannot depend on a separately removable method for access to the value.

### A type without a needed part is the author's business

`Eq` needs `PartialEq`. If an author removes `PartialEq`, should `Eq` go as well, or is the declaration wrong? Neither
can be decided from the declaration. The usual reason to remove a trait is to write it by hand, and then `Eq` is right
to stay. Removing it silently would take away something that the author did not name, and an error would forbid the very
use that `without` is for.

Typekin therefore removes exactly what is named and doesn't check whether the rest fits together. If nothing fills the
hole, rustc reports the missing trait at the name of the type. A table of dependencies in the macro could only repeat
that, and it could not see a handwritten implementation.

Removing a known part that is already absent changes nothing, since the author gets what they asked for. An unknown name
is an error, because it is a typing mistake. Overlays that are no group of parts, such as roles and storage, cannot be
removed this way: not writing one has the same effect. Where a supported derive and a generated implementation compete,
only one can own the trait, so the derive needs the removal of the part.

## Rejected alternatives

- **Per-function opt-outs.** A shared trait cannot omit one method. Choices that exist only for inherent methods would
  need different dependency rules for checked methods, conversions and constructors.
- **Dependency checking by the macro.** It would have to reject `without = partial_eq`, or remove everything that needs
  `PartialEq`. Both are wrong for an author who writes `PartialEq` by hand. The danger that seemed to call for such a
  check is the `Deref` example above: a name that still resolves, but to something else. The rule for generated code
  rules that out, and every other missing part is an ordinary compile error.
- **Removal per overlay.** A removal inside one layer can be undone by the next one, so a reader has to evaluate the
  whole list to see whether a part is missing.
- **Separate automatic and manual macros.** Both would need the same rules for generics, layout and validation, yet
  neither choice identifies which behavior the caller wants to replace.
- **Independent protocol and representation switches.** Removing a required friend trait breaks its consumers. A second
  representation or optional numeric `Copy` would invalidate assumptions of other types (ADR 0019).

## Consequences

Replacing `count_ones` costs the entire `core_bits` group. The caller supplies any remaining methods they need. In
exchange, the same selection works in both modes, and changes to private helper names do not affect it.

`without` can leave a type that doesn't compile. The error then comes from rustc and names a trait, not the setting.
With the `nightly` feature the remaining comparisons are `const` implementations, so a handwritten `PartialEq` beside
them has to be `const` too, unless the type has `without = konst` (ADR 0010).
