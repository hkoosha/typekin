# ADR 0028: Named flags and flag sets

- Status: Accepted

## Context

A permission check might require exactly one declared flag, while a relay needs to forward combinations and bits
introduced by a newer producer. Even the union of all known bits may be forbidden: a device can allow `Read` or `Write`
but not both.

## Decision

### A flag, a set and a mask answer different questions

An argument of type `Permission` can require one declaration such as `Read`. The result of `Read | Write` cannot in
general have that type: a composite need not be a declared discriminant. Conversely, accepting any integer where the
argument is required would lose the very restriction the enum gives the caller.

`bitflag` pairs a nonempty unit enum for individual flags with a transparent integer-backed type for sets. The two types
share an explicit representation, visibility and compiler settings. The enum names patterns, which may overlap. The set
has its own validation and can represent unnamed patterns. Its domain includes zero for the empty set. Each named flag
is a set constant, so its validity is a declaration-time obligation even when callers cannot invoke constructors in
constants (ADR 0010).

The distinction matters even for a query that never returns a set. Suppose a device permits one of three modes at a
time. Detecting unknown bits requires considering the union of all three modes. Constructing that union as a value
would make the query fail for every input, including a valid single mode.

The **known mask** is the union of the patterns, not a set value. With flags `1`, `2` and `4` and valid sets
`{0, 1, 2, 4}`, queries still have a mask of `7`. Raw constructors can reject, discard or retain unknown bits, but the
resulting set still has to be valid. Bitwise operations and shifts likewise validate the resulting bits, not each
operand as a set. Complement is relative to the known mask and drops unknown bits. Enum friendship grants only bitwise
participation, since a result need not name a variant. Construction belongs to the set (ADR 0024).

### Which bits a name accounts for

A relay needs the same information after a detour through text. A printer that clears a flag's bits as soon as it prints
its name can lose a second, overlapping name. With `A = 1` and `C = 5`, clearing `A` from 5 leaves 4, which is not `C`.
Yet the original set contains all of `C`, and its name would explain that remaining bit.

Text and iteration share the `bitflags` convention. In declaration order, a name represents a fully present flag that
contributes at least one as-yet unnamed bit. A zero flag therefore has no printed name. Hexadecimal residuals preserve
all remaining bits without allocation, including in the Serde text form (ADR 0037). With `A = 1` and `C = 5`, the bits
`13` have the spelling `A | C | 0x8`.

Testing presence against the original and contribution against the remainder answers both questions. It also explains
why an unrecognized bit is data to preserve rather than a failure to find an enum variant.

## Rejected alternatives

- **One integer-backed type with named constants.** It cannot express the requirement that an argument be exactly one
  declared variant. Conversely, an enum alone cannot represent every combination safely.
- **An implicit `isize` representation or two sources for `repr`.** The first makes width target-dependent; the second
  lets the enum and its set disagree.
- **Reserved or opt-in names for numeric bounds.** A variant can itself be named `MAX`. Bounds on the domain avoid that
  collision and describe accepted patterns rather than the known mask (ADR 0023).
- **The full numeric interface.** Arithmetic, negation, float conversions and clipping interpret a pattern as a
  magnitude. Integer complement also introduces undeclared bits.
- **Set values for masks or intermediate operands.** A query or valid operation could fail on an intermediate value.
- **Printing only disjoint flags or only names.** The first renders `5` as `A | 0x4`; the second loses bits. Decimal
  residuals introduce a second grammar without improving fidelity.

## Consequences

The enum and set remain distinct even for the same bits. Valid flags need not be closed under union. Adding a flag can
change the printed spelling of an existing set without changing the bits that round-trip.
