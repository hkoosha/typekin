# ADR 0033: Parsing validates text without replacing it

- Status: Accepted

## Context

A configuration value may need to parse as a socket address while retaining exactly what the user wrote. Storing only
the address loses that spelling. A boolean validation callback discards the parser's explanation of a failure.

## Decision

`parsed = T` names a `FromStr` type. Require parsing to succeed when constructing or changing the text. Run the parser
after the cheaper declarative checks and before `valid` callbacks, which still receive the original `&str` (ADR 0030).
Neither a literal domain nor another wrapper's successful parse substitutes for running this parser.

```rust
#[typekin::text(parsed = std::net::SocketAddr, error = BindAddressError)]
pub struct BindAddress(String);

let bind = BindAddress::try_from_str("[0:0:0:0:0:0:0:1]:8080").unwrap();
let address: std::net::SocketAddr = bind.parsed();
assert_eq!(bind.raw(), "[0:0:0:0:0:0:0:1]:8080");
```

Keep only the text. `parsed(&self) -> T` parses it again and returns the owned result. This assumes the parser continues
to accept the same spelling. If it rejects a stored value, panic rather than treat the failure as impossible for memory
safety.

With a named error, `Parse(T::Err)` preserves the parser's error. Require `Display` for the explanation, not `Clone` or
`Debug`. Error display and Serde rejection append that explanation rather than the input string. Unit errors discard the
payload; construction panics retain only the static message (ADR 0007).

Parsing requires a call to the caller's `FromStr` implementation. Do not silently weaken a constant constructor to
accommodate a runtime parser. For a `&'static str` wrapper whose constructor would otherwise be const, choose
`konst = read` or `none`, not an older compiler date (ADR 0010). Parsing also rules out a checked literal macro and a
statically proven empty default. Only declarative constraints can contribute to a friend's proof; the target always
performs its own parse.

## Rejected alternatives

- Caching `T` beside the text breaks transparent layout, imposes cloning requirements and requires edits to keep two
  representations synchronized.
- Passing `&T` to callbacks introduces a second validation convention and hides spelling differences from checks that
  need to see them.

## Consequences

Equality, hashing and serialization distinguish spellings even when they parse to the same value. Each `parsed()` call
pays for a parse; callers that need the value repeatedly can keep it. A named error can grow with `T::Err`.
