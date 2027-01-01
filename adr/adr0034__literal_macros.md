# ADR 0034: Compile-time checked literals with `lit!`

- Status: Accepted

## Context

A call to a `const fn` in an ordinary function can still run at runtime. An invalid port fixed in source could therefore
go undetected until that function runs. A literal in a rarely called function is precisely where a deferred panic is
easy to miss.

## Decision

### When the compiler is obliged to check

Making the constructor eligible for constant evaluation leaves the caller responsible for putting it in a constant
context. A macro can introduce that obligation at the expression.

`typekin::lit!(443 as Port)` is one public macro for all types. Both of its forms evaluate the constructor in a
constant, so nobody can forget the `const`, and an invalid value never panics at runtime. They differ in what the
constant can depend on:

- A `const` item has the useful property that the compiler checks its initializer even when no caller needs the
  enclosing function. So `lit!(443 as Port)` reports an invalid value during `cargo check`. The price is lexical: the
  item cannot use the generic parameters of the function around it, and it cannot infer a type argument.
- An inline `const` block can do both, but there may be no value to evaluate until a concrete instantiation exists. So
  `lit!(const 1 as Packet<D>)` may report an invalid value only during `cargo build`.

### How one macro can construct every type

A macro in another crate knows nothing about the declaration of `Port`. It needs something that every type offers under
one name, and that panics with the message of the type. `try_make` offers the first but not the second: a macro can only
unwrap its error, and the error is a raw value without a message. A trait method would serve both, but trait methods are
not constant on stable (ADR 0010).

Every type with a constant `try_make` therefore has a hidden inherent function, `__make_or_panic`. It calls `try_make`
and panics with the type's message for an invalid value. The type knows how it is constructed and what it accepts; the
macro knows only where constants are evaluated.

A public function that panics on invalid input looks like the runtime constructor that this design wants to avoid. Two
things keep it from being one. It is hidden and its name marks it as generated, so it is not part of the API. And `lit!`
only names it inside a constant, where its panic is a build error. This is also why the function exists under `checked`
(ADR 0008).

### Which type is meant

The caller writes the type as an ordinary path in the same expression. Rust resolves it, through imports, aliases and
generic arguments, in the way it resolves every other type there. Nothing about the macro depends on the name of the
type or on where it was declared.

The value comes first, as in a cast. Rust's macro rules do not allow an arbitrary expression before `as`. A literal or a
name can stand alone; anything longer needs parentheses, which also keep `lit!((MAX + 1) as Port)` readable.

### Which types take part

Integers, floats, packed records and the generated value types of bitflags take part wherever `try_make` is constant,
with or without a domain. `without = konst` on a type with a domain removes the function, and a bitflag value type that
the author writes has none, since typekin does not own its constructor.

Of the text types, only those that store a `&'static str` take part. The value of a literal is the constant itself, and
a `String`, `Box<str>` or `Arc<str>` needs an allocation at runtime (ADR 0031). Checking such a text at compile time and
building it later would need a second function and a proof that connects the two, for a check that `try_from_str` does
at runtime anyway.

## Rejected alternatives

- **A generated macro for each type, such as `port!(443)`.** It can print the written value and can build owned text.
  But its name derives from the type's name, so it can be a keyword or hide a macro of Rust (`Ref`, `Line`). It and its
  type have to be in scope together, and another type of the same name in that scope is a different type with different
  rules. A public one is exported at the crate root, where the names of all modules meet. Each of these needs a setting
  or a guard, while a macro that is given the type has none of the problems.
- **A const-generic constructor** such as `Port::lit::<443>()` would exclude floats and text, and move errors into
  generated code.
- **A visible panicking constructor** would defer failures to runtime wherever the caller forgets the constant context.
- **A trait for the constructor** would need constant trait calls, which stable Rust does not have.
- **An unchecked constructor for text** that was checked before would permit the substitution of other text.

## Consequences

Valid literals need no runtime validation. The error shows the domain and the line of the call, but not the written
value as part of the message. Each type reserves one more inherent name, `__make_or_panic`. Code that calls it directly,
outside a constant, can panic at runtime; the name and the missing documentation are the only things in the way.
