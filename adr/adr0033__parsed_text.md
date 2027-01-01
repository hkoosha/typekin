# ADR 0033: Parsing validates text without replacing it

- Status: Accepted

## Context

`[0:0:0:0:0:0:0:1]:8080` and `[::1]:8080` denote the same socket address. A configuration editor needs to reject
malformed addresses with the parser's explanation, yet preserve whichever spelling the user supplied. Storing the
address loses that distinction; a boolean callback loses the explanation.

## Decision

### What a successful parse establishes

Parsing the long address and printing the result can produce the short address. That is a useful normalization for a
network stack but a destructive edit for a configuration file. The editor needs the parser as an authority on syntax,
not as the owner of the stored value.

`parsed = T` makes success of `T::from_str` a condition of membership, not a change of representation. The type stores
only the text. The parser sees the original spelling after declarative checks, as do subsequent validation callbacks. A
successful parse by another type says nothing about what this invocation will accept.

A boolean predicate such as `s.parse::<T>().is_ok()` already answers the membership question. What it discards is the
only evidence a caller may have for distinguishing, for example, an invalid address from an invalid port. Asking the
caller to parse again on failure would duplicate the work and could produce a different explanation.

The named construction error retains `T::Err`. Its display and a Serde rejection use the parser's explanation rather
than appending the input. The unit error discards the payload.

### Why reading the address costs another parse

Keeping the successful parse would optimize a different use case. An editor that never opens the socket would carry a
second value through every copy and edit. The parser's result might not even be cloneable. More importantly, an edit of
the spelling would now have two representations to update together.

`parsed()` parses the stored spelling again and returns an owned `T`. A parser can depend on external state, so success
at construction is not a safety guarantee. If the parser now rejects the spelling, `parsed()` panics.

This tradeoff relies on no undocumented promise of purity from `FromStr`. A parser consulting a changing registry can
disagree with itself. Treating the second rejection as impossible in unsafe code would give arbitrary safe parser
implementations authority over memory safety.

## Rejected alternatives

- A cached `T` would break transparent layout, put extra bounds on cloning and require edits to keep the two values
  synchronized.
- Callbacks over `&T` would introduce a second validation convention and hide differences in spelling.

## Consequences

Equality, hashing and serialization distinguish the two spellings. Each `parsed()` call costs a parse, and a generated
error can grow with `T::Err`. Because `FromStr` is a runtime operation, parsing precludes constant validation and a
statically proven empty default. `lit!` accepts only `&'static str` texts with a constant constructor (ADR 0034), so no
parsed text can be written as a literal.
