---
type: domain
title: "Bitflag"
description: "Enum and value types, validation, masks, iterators and the text grammar."
sources:
  - resource: "typekin bitflag emitter and its method table (src/typ/bitflag/); ADR 0028"
---
# Bitflag

- Bitflag takes a non-generic enum with unit variants, at least one; its numeric representation is the required
  `repr = Type`, and a `#[repr(..)]` on the enum is an error (typekin writes it). The enum always derives `Clone` and
  `Copy`, and the value type (`{Enum}Value` unless renamed with `value_name`) always has its integral impls. The
  root selects the expansion mode and constness for both. The value type, its errors, and its parse error take the
  enum's visibility. A variant named like a constant the value type gets (`BITS` with an inline `core_bits`) is an
  error.
- The root takes only the overlay `unsafe`, which covers the value type. Bitflag's nested integral configuration takes only storage overlays (not narrow or pattern) and rejects non-`Self` output and nonzero
  storage. Its declared domain must include zero. Masks, queries, and iterators read raw bits (`KNOWN`, the variants'
  union) and never build `all()`; `from_bits` returns `None` for unknown bits and for known bits the nested validation
  rejects; `from_bits_truncate` clears unknown bits before validating and panics if the result is invalid.
  `from_bits_retain` keeps unknown bits and validates the result. Complement discards unknown bits and inverts the
  known ones. Combine raw operand bits and validate only the resulting set; a friend's bits need not form a valid set.
  With validation, a `const _` per variant evaluates its constant, so `cargo check` rejects a flag the nested
  validation excludes.
- A bitflag value type is a set, not a number: its nested configuration clears `+`, `-`, `*`, `/`, `%` (their
  assignments follow) and the conversions to `f32` and `f64` beside `Neg` (`bitflag::parse_integral`); the bitwise
  operators and shifts stay. Of the `core_*` groups it keeps only `core_bits`; the others, `core_ascii` included, are
  errors in `integral = [..]`. Its methods have one name each, the `bitflags` crate's where it has one (ADR 0028); add
  no alias.
- Bitflag text uses an allocation-free retain grammar: names separated by ` | ` and hexadecimal unknown bits round-trip
  subject to nested validation. Parsing and Serde trim nothing: a space outside the ` | ` separator, or a `|` without
  its spaces, is an error. Hexadecimal bits take no sign: `0x+5` is an error. `Display` and the flag iterators follow the `bitflags` rule: a flag is named while the
  value holds all of it and the bits not named yet some of it, so a zero flag never is.
- The value iterator (`iter`) yields the bits no flag accounts for as a last set, and leaves them out where the nested
  validation rejects them by themselves. It never panics on a valid value.

Check [root and nested friends](friends.md), [integral overlays](overlays.md), [storage](storage.md), [Serde](backed-types.md) and [FlagSet](facets.md#family-specific-traits) for interactions.
