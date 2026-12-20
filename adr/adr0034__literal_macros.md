# ADR 0034: Compile-time checked literal macros

- Status: Accepted

## Context

A value fixed in source should fail at its use site if it violates the wrapper's invariant, even inside a function. A
`const fn` alone does not force compile-time evaluation. A second problem is that some wrappers, such as owned text, can
check a literal at compile time but cannot construct the value there.

## Decision

Give each eligible type a macro named after the type in snake case. It accepts a constant expression, not just a literal
token. Report a rejection with the type's validation message and the expression as written (ADR 0007).

```rust
#[typekin::integral(domain = 1..=1023 | 49_152..=65_535)]
pub struct Port(u16);

const HTTPS: Port = port!(443);

#[typekin::text(len = 1..=8, chars = ascii_lowercase)]
pub struct ChipName(String);

#[typekin::text(domain = {"draft", "published"})]
pub struct Stage(&'static str);

const DRAFT: Stage = stage!("draft");
let chip = chip_name!("smc"); // checked at compile time, allocated at runtime
```

For validated integers, floats and bitflag value types, use the const `try_make` as the check and constructor. Provide
the macro by default when that is possible. A bitflag's variants are already constants. For text, default to the macro
for a literal domain or declarative constraints, independently of the owner's allocation needs. Text callbacks require
explicit opt-in because the declaration cannot establish that they are const. Parsing cannot participate (ADR 0033).

`without = lit_macro` opts out. `with = lit_macro` can request a macro even without validation, but cannot make a
runtime-only check const. A checked literal requires a const-callable validation path at the selected level (ADR 0010).

### Evaluation and generics

Use a block-local constant item for `port!(443)` so `cargo check` evaluates it even in a function body. For a generic
wrapper, `packet!([Out]: 7)` supplies the arguments. Omit them in this form only when defaults suffice. The colon
distinguishes arguments from a value such as `[5, 6, 7][0]`.

A constant item cannot capture an enclosing function's generic parameters. `packet!(const 1)` instead uses an inline
const block and can infer the arguments; `packet!(const [D]: 1)` names them explicitly. This form trades early
diagnostics for generic use: evaluation may wait until the function is instantiated.

### Proof of a text literal

Validate the `&'static str` as for ordinary construction. A successful check creates a type-specific proof whose private
field holds the validated slice. The constructor takes the slice from the proof, preventing substitution of another
input. A callback's rejection reason need not be dropped during const evaluation.

The ordinary form checks in a constant item and obtains the proof from an inline const block, so the caller need not
name its type. Build owned text at runtime without release revalidation. For a static slice the result itself can be
constant (ADR 0031). The selected `konst` level determines whether a constant call can use the `TextKin` trait or needs
a type-specific entry point (ADR 0026). This choice is independent of facet sharing.

### Binding the macro to its declaration

Expose the macro beside the type with matching visibility. Reject names that are keywords or shadow prelude macros;
`lit_name` chooses another name. Public macros need distinct crate-root exports even when their public names coincide in
different modules.

By default the type name resolves at the call site. Check its declaration fingerprint against the one in
`IntKin::DOMAIN`, `FloatKin::DOMAIN` or `TextKin::DOMAIN` (ADR 0026). The type name and crate-relative source location
distinguish declarations without depending on the checkout directory or generic arguments. Use that distinction for
public exports too. This guards against accidental name capture, not forged validation proofs.

`lit_path = crate::net::Port` instead binds the macro to the defining crate. Check at the declaration that the path
names the annotated type, even if nobody invokes the macro. Use the path to distinguish exports. This also handles
repeated macro-generated declarations that share one source location.

## Rejected alternatives

- `Port::lit::<443>()` excludes floats as const parameters, points errors into generated code and needs inline const
  evaluation. A single `typekin::lit!(Port, 443)` lacks the declaration's knowledge of how to construct it.
- A panicking runtime constructor delays failures. An unchecked text constructor lets callers bypass validation.
- Requiring a path for every macro adds an explicit configuration argument even when the type name resolves at the call
  site. Inferring modules from files fails for inline modules and custom paths. Numbering exports by expansion order
  makes names unstable across builds.
- A dedicated guard method per type or on a hidden helper duplicates information the shared domain can carry.

## Consequences

Ordinary literal calls report invalid values during `cargo check` and require no runtime validation in release builds.
For text, this form evaluates the check twice at compile time. Each macro occupies a name, and callers using the default
binding must bring both the intended type and the macro into scope.
