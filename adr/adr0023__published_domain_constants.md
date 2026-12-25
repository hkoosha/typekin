# ADR 0023: Numeric domain extremes and text

- Status: Accepted

## Context

A port type stored as `u16` can accept only `80` and `443`. A caller choosing the lowest usable port needs a value the
type accepts, not the lower bound of `u16`. A callback could even reject both endpoints of a range without revealing
which values remain.

## Decision

### A bound a caller can use

Returning the primitive's lower bound as a `Port` would construct a value the producer rejects. Returning it as a bare
integer instead would leave callers to rediscover the first usable port. The question a default or a diagnostic needs
answered is about actual members, not about an enclosing interval. The upper bound used by another crate's fit proof
answers a different question.

`DOMAIN.min()` and `DOMAIN.max()` return the least and greatest **accepted** values as values of the type. Both are
optional and available in constant expressions in every mode. `DOMAIN.domain_dsl()` gives the domain as written. The
same domain object carries public facts for proofs (ADR 0026), which cover every raw value where callers can write the
field directly.

Publishing the expression lets a diagnostic explain the restriction without restating it. A message derived just from 80
and 443 would misleadingly suggest that every intervening port is usable. Boundaries alone also do not identify a member
on the open side of a floating-point interval.

The ordering is over representable values of the declared type. Integer bounds are the outermost members at the target
pointer width, even across holes. For `0.0..1.0` on `f32`, the greatest member is `1.0_f32.next_down()`. NaN is not a
numeric extreme, and `+0.0` represents zero when both signs qualify. Unrestricted types have the primitive integer
bounds or both float infinities, and the expression `_`. If either extreme is unknown, including for a NaN-only set,
both are absent.

### An expression without bounds

`count_ones in {3}` has no bounds typekin computes, and a function hides them. That is when a reader needs the
expression most, and it is no less true: it names the functions too, `1..=9 & self::is_odd(_)`. It therefore does not
depend on the bounds. It comes back in the domain language, the set first and then the functions, with each path as the
author wrote it.

### An expression for every type

A reader should be able to reconstruct what a type accepts from its published expression. An absent expression cannot
say whether the type accepts everything or merely does not tell. Every generated type therefore has one, in the syntax
of its own declaration:

- `_` for a numeric type that accepts every value, which `domain = _` also declares. `..` would not do: for a float it
  excludes NaN.
- A packed record's fields, `#[bits(0..8)] id: PageId`. The record cannot see the domain of a field's type, but names
  the type, which publishes its own.
- The arguments that restrict a text, `len = 1..=8, domain = self::is_slug(_)`, or `domain = _`.

Only a handwritten type can lack the expression, because nobody else knows its rule. A function appears by name, not by
what it does, and settings that do not restrict values, such as friends, are not part of the domain.

### What to do when a bound is unknown

Failure to find a minimum need not make a perfectly useful validator illegal. Nor does it justify reporting a primitive
minimum that construction would reject. An optional answer places the obligation on the consumer that actually depends
on it. A caller needing a constant can require `const { Port::DOMAIN.min().unwrap() }` and get a compile-time failure
there; generic code can handle absence without requiring a second trait or an expansion mode with shared behavior.

## Rejected alternatives

- **Inherent `MIN`, `MAX`, `DOMAIN` or a separate `Bounded` trait.** Inherent names can collide with flag variants. A
  facet trait makes access depend on the expansion mode.
- **A `domain_consts` switch or a declaration error for unknown bounds.** Both make the author decide whether callers
  can do without the bounds.
- **Estimated endpoints.** Samples can miss changes in a float lens or multiple test and cannot justify constructing a
  value of the type.
- **An expression only beside known bounds.** This hides it exactly where the pair cannot help.
- **No expression where no domain is written.** It would mean both "every value" and "unknown".
- **Bit ranges in the domain language, for packed records.** Validation, proofs and diagnostics would all have to
  support a second way to declare a field.

## Consequences

A caller can require a bound in a constant and incur a compile-time error at that use. Even a known pair says nothing
about the validity of intervening values.
