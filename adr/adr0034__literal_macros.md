# ADR 0034: Compile-time checked literal macros

- Status: Accepted

## Context

A call to a `const fn` in an ordinary function can still run at runtime. An invalid port fixed in source could therefore
go undetected until that function runs. Conversely, a string literal can be checked at compile time even when its owner
needs a runtime allocation.

## Decision

### When the compiler is obliged to check

A literal in a rarely called function is precisely where a deferred panic is easy to miss. Merely making the constructor
eligible for constant evaluation would still leave the caller responsible for putting it in a constant context. A macro
can introduce that obligation at the expression, while retaining the original tokens for the diagnostic.

A literal macro belongs to one wrapper declaration and has its visibility. It requires a constant expression and forces
the declaration's validation at the call site. Rejection reports the type's validation message and the expression as
written. For numbers and bitflag sets the constant constructor supplies both the check and the value.

A separate constant item has the useful property that the compiler checks its initializer even when no caller needs the
enclosing function. The price is lexical: the item is not a closure over that function's generic parameters. An inline
constant can use those parameters, but there may be no value to evaluate until a concrete instantiation exists.

The ordinary form, such as `port!(443)`, reports invalid values during `cargo check`. It cannot capture an enclosing
generic parameter. The explicit `const` form permits that dependency, but evaluation may wait until instantiation.

### What can cross from compilation to execution

For `String`, requiring the final wrapper to be a constant would rule out a check that needs only the literal's bytes.
Passing a boolean success flag to a runtime constructor would go too far the other way: a caller could reuse success for
`"tcp"` to construct `"invalid"`.

For text the check and construction are separate. A successful check produces a type-specific proof containing the
validated static slice. Construction takes the text from that proof, so a caller cannot substitute unchecked bytes. An
owned string can then be allocated at runtime, while a static slice can remain a constant (ADR 0031). Eligibility
depends on constant validation at the selected compiler baseline, not on whether construction needs allocation.

### Which declaration checked the expression

A macro imported from a networking module and a local type might both use the name `Port`. If the local port accepts
zero and the networking one does not, a successful call to `port!(0)` could silently check the wrong rule. The name
alone is therefore insufficient. The macro also cannot infer a unique module path from the source file: several modules
may live in one file.

By default the type name resolves at the call site. The type's name and source location identify the declaration in its
published domain (ADR 0026) and distinguish public exports. This guards against accidental capture of another type with
the same name. An explicit `lit_path` instead binds the macro to a checked path in the defining crate, distinguishing
even repeated declarations at one source location.

The explicit path matters in particular when a macro generates two declarations at the same location. In that case even
a reproducible location-based identity cannot tell the exports apart.

## Rejected alternatives

- A const-generic constructor such as `Port::lit::<443>()` would exclude floats and move errors into generated code.
- A single `typekin::lit!` would lack the declaration's knowledge of construction.
- A panicking runtime constructor would defer failures. An unchecked text constructor would permit substitution.
- Mandatory paths would burden even unambiguous calls. File-based module inference fails for inline modules and custom
  paths, and export numbering by expansion order would make names unstable across builds.
- A dedicated guard method on the wrapper or a hidden helper would duplicate the identity in the domain.

## Consequences

Valid literals need no runtime validation in release builds. The ordinary text form pays for early diagnostics with two
compile-time checks. Each macro occupies a name, and default binding requires both the macro and its intended type in
scope. The identity check detects name collisions, not forged proofs.
