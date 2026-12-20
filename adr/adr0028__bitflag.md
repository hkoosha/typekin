# ADR 0028: Named flags and flag sets

- Status: Accepted

## Context

A permission can be one declared flag, such as `Read`, or a set, such as `Read | Write`. A newer producer can also send
bits that an older reader cannot name. An API that requires one declared flag must not accept arbitrary sets, but a
reader that forwards sets must be able to preserve unknown bits.

## Decision

`bitflag` keeps the nonempty unit enum for individual flags and pairs it with a transparent integral wrapper for sets.
For `Perm`, the set type is `PermValue` unless named with `value_name`. It has the enum's visibility. `repr` explicitly
chooses the integer for both types. A variant need not be a single bit: flags can overlap.

The root selects one `konst` level and expansion mode for both types. The nested `integral` declaration constrains the
set. Its domain must include zero, the empty set. Each named flag must also pass validation at compile time because it
is a constant of the set type. This requires const-callable validators and rules out `konst = read` with callbacks (ADR
0010). Combinations need not be valid just because their members are.

**Distinguish known bits from valid sets.** The known mask is the union of the declared bits. Queries and iterators use
the mask directly. For flags `1`, `2`, and `4` with domain `{0, 1, 2, 4}`, the mask is `7`, not a valid set. `from_bits`
rejects unknown bits, `from_bits_truncate` removes them, and `from_bits_retain` keeps them. Validation applies to the
bits that actually become a value.

**Use set algebra.** Bitwise operators and shifts act on the bits. Complement flips only within the known mask and drops
unknown bits. Named set operations such as `union` support constant evaluation on compiler baselines where the
corresponding operator traits cannot. Root friends grant only `Bit` for enum-left operations: constructing the enum from
arbitrary bits would not guarantee a declared variant. Construction and other set capabilities belong to the nested
wrapper (ADR 0024). Combine the operands' bits first and validate the result once: a friend's bits need not form a valid
set on their own.

**Retain bits in text.** Follow the `bitflags` grammar without allocating. In declaration order, print a flag if all its
bits are present and it contributes at least one unnamed bit. Iteration uses the same rule. With `A = 1` and `C = 5`,
`5` prints as `A | C`; a zero flag never appears. Append any remaining bits in hexadecimal, as in `A | C | 0x8`. Parsing
and Serde's text form (ADR 0037) preserve those bits subject to set validation.

The set publishes its domain through the same interface as other integer wrappers (ADR 0023, ADR 0026). Its numeric
extremes describe accepted bit patterns, not the union of named flags.

## Evidence

With an opaque validation callback on x86-64, both enum–enum and set–enum union match hand-written code that checks only
the result at optimization levels `1`, `2`, `3`, `s`, and `z`. A control that also validates the right-hand variant
differs at `1`, `2`, `3`, and `s` (ADR 0040).

## Rejected alternatives

- **One integer wrapper with named constants.** It cannot express the requirement that an argument be exactly one
  declared variant. Conversely, an enum alone cannot represent every combination safely.
- **An implicit `isize` representation or two sources for `repr`.** The first makes width target-dependent; the second
  lets the enum and its set disagree.
- **Reserve inherent names for numeric bounds or make them opt-in.** A variant can itself be named `MAX`. Keeping bounds
  on the domain avoids that collision without making flag sets an exception.
- **The full numeric interface.** Arithmetic, signed negation, float conversions and clamping treat a bit pattern as a
  magnitude. Integer `!` also introduces undeclared bits. Use the raw integer for numeric work.
- **Constructing sets for masks or intermediate operands.** This can reject a query or a valid result and can run
  validation three times for one union.
- **Printing only disjoint flags or only names.** The first renders `5` as `A | 0x4`; the second loses bits. Decimal
  residuals introduce a second grammar without improving fidelity.

## Consequences

The enum and set are distinct types even when their bits agree. Adding a flag can change the printed spelling of an
existing set without changing its bits. Code that needs a fixed numeric representation can use the raw form.
