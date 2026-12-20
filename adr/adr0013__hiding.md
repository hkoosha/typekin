# ADR 0013: Isolating wrapper construction

- Status: Accepted

## Context

In Rust, a private tuple field is accessible throughout its defining module. Beside `struct Port(u16)`, safe code can
write `Port(0)` or assign to `.0` without running validation. A proof about valid ports then applies to an invalid
operand. Even if the constructor itself is safe, a later unchecked operation can cause undefined behavior (ADR 0011).

## Decision

Define each numeric, text, bitflag or packed declaration and its generated code in one private child module. An embedded
tree shares that module. Re-export the type and its public companions at the declaration site with their intended
visibility. Isolation is mandatory for wrappers. Standalone trees and friendship protocols have no wrapper field to
protect; standalone friendship also requires access to the author's construction logic.

Preserve the scope of each name, not the spelling of each visibility. A private type becomes visible to the parent
inside the child, but its private field stays private to the child. A restricted visibility such as `pub(super)` moves
one level out when applied inside the child, not when applied to a re-export in the parent. An explicitly visible field
remains accessible, so its contents cannot establish that validation has run.

Resolve caller paths explicitly rather than importing the caller's namespace. This applies to the declaration's bounds
as well as to configuration such as friend types and callbacks. For example, a validator `is_port` in the parent becomes
`super::is_port`. Adjust `self::` and `super::` for the extra level. Absolute and crate-root paths retain their anchors.
Primitives, prelude names, standard crates, generic parameters and names defined in the child resolve there directly. Do
not interpret strings or opaque macro arguments as paths.

Documentation alone may import the parent's names for intra-doc links on the item, its fields and its variants. Other
expansions use the type's public interface, including its proof traits (ADR 0026), never a guessed path to its private
module.

## Rejected alternatives

- **Make isolation optional or configurable.** Letting the declaring module bypass validation undermines proofs and
  conversions even when generated code is entirely safe.
- **Put the embedded tree in a second sibling module.** This creates another caller-visible name and forces the wrapper
  and its markers to cross a privacy boundary even though they form one declaration.
- **Seal generated traits or hide helpers in an anonymous constant.** Neither prevents the declaring module from using
  the tuple constructor.
- **Make everything public inside the child or publish the child itself.** Widening a type's visibility can expose a
  private associated output and fail Rust's privacy checks. Publishing the module gives every export a second public
  path.
- **Import the parent with a glob, even in selected blocks.** A parent `const value` can turn the binding in
  `Some(value)` into a constant pattern. Reserving additional names cannot prevent all such collisions. Moving
  documentation onto the re-export alone leaves links on fields and variants unresolved.
- **Prefix all paths with `super::` or create aliases beside the declaration.** The first breaks prelude names such as
  `String`; the second adds generated names to the caller's namespace. Inferring a sibling module from a type path also
  fails for aliases and re-exports.

## Consequences

Even the declaring module uses constructors and `raw()` for private fields. Privacy makes it possible to rely on
validation; it does not prove any particular range.

Use `::uuid::Uuid` or an imported name for an external dependency, and `self::Result` for a local name shadowing the
prelude. Where a path must be adjusted, use a named constant rather than a macro invocation. A child module inside a
function cannot see function-local items, so shared callbacks and types belong at module scope.

The private module normally uses `__` plus the snake-cased type name to avoid shadowing ordinary modules and crates.
`HTTPServer` and `HttpServer` both claim `__http_server`; they need distinct names or separate modules.
