# ADR 0013: Isolating typekin type construction

- Status: Accepted

## Context

In Rust, a private tuple field is accessible throughout its defining module. Beside `struct Port(u16)`, safe code can
write `Port(0)` or assign to `.0` without running validation. A proof about valid ports can then justify an unchecked
operation on an invalid operand (ADR 0011). The same shared scope lets a caller's names change what generated code
means: a constant named `value` can turn the binding in `Some(value)` into a constant pattern.

## Decision

### A boundary inside the declaring module

A private constructor function would not close the tuple-construction path. Rust checks privacy from the module
containing the field, not from the point at which the macro was applied. Moving that field one module deeper separates
code entitled to create a value directly from application code, including the rest of the very file declaring it.

Each type declaration defines a privacy boundary inside the declaring module. The type, its generated code and any
embedded tree share one private child module. Re-exports give the type and its companions their declared reach at the
original site. A private type is accessible to the parent, but its private field is not. An explicitly visible field
retains its reach and therefore provides no assurance that validation ran. Standalone trees and friendship protocols
have no typekin type field to protect, and standalone friendship needs access to the author's construction logic.

### What names cross the boundary

Moving the item solves the privacy problem but changes where Rust resolves paths. Importing the whole parent would make
the validator visible again and also bring back the `value` constant. Prefixing every name with `super::` has the
opposite problem: a prelude name such as `String` need not exist in the parent as an item at all.

The boundary separates names in both directions. Generated code refers to caller names by their scope rather than
importing the parent namespace. A validator `is_port` in the parent is `super::is_port` inside the child, whereas a
generic parameter belongs to the declaration itself. Documentation can use the parent's names for links on the item,
fields and variants without bringing those names into ordinary builds.

A module alone also cannot reserve an inherent method name. An `impl Port` in the parent and one in the child contribute
to the same namespace. Even a private proof helper would prevent the author from using that name. A separate carrier
gives those helpers their own namespace while still tying a generic proof to the particular parameters of its type.
Other declarations need only the type's public interface, including its proof traits (ADR 0026).

## Rejected alternatives

- **Optional isolation.** Bypassing construction invalidates proofs and conversions even in entirely safe expansions.
- **A separate sibling module for an embedded tree.** This introduces another name in the parent and separates the
  type from its own markers across a privacy boundary.
- **Sealed traits or helpers in an anonymous constant.** Neither prevents a direct call to the tuple constructor.
- **Public items throughout the child, or a public child module.** Widening a type's visibility can expose a private
  associated output and fail Rust's privacy checks. Publishing the module gives exports a second public path.
- **Glob imports, even in selected blocks, or a reserved list of bindings.** Neither excludes every parent constant that
  can change a pattern. Documentation only on the re-export leaves links on fields and variants unresolved.
- **Uniform `super::` qualification or aliases beside the declaration.** The former breaks prelude names such as
  `String`; the latter adds names to the caller's scope. A guessed sibling path also fails through aliases and
  re-exports.
- **Private or prefixed inherent helpers.** A method with the same name in another inherent implementation in the crate
  still collides. Neither privacy nor a prefix reserves an inherent name.

## Consequences

Even the declaring module goes through the type's API for private values. Isolation makes validation enforceable; it
does not prove any particular range.

Some paths need an explicit origin: `::uuid::Uuid` names a dependency, and `self::Result` distinguishes a local name
from the prelude. A path inside an opaque macro call cannot be relocated. A child module cannot see function-local
items, and two names such as `HTTPServer` and `HttpServer` can still collide at the generated module name. Author names
that move into the child, such as the type's or that of a chosen error, cannot start with a lowercase letter: beside a
tuple struct named `value`, generated code could not bind a variable of that name.
