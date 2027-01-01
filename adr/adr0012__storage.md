# ADR 0012: Integer storage and layout

- Status: Accepted

## Context

Rejecting zero in an `Id(u32)` constructor does not give `Option<Id>` a spare bit pattern or tell the compiler that
`n / id.raw()` has a nonzero divisor. A field of type `NonZero<u32>` conveys both facts even after a load from memory.
Other restrictions can also leave spare patterns, but exposing them can change the size or the meaning of the bits.

## Decision

An integer-backed type has one representation, independent of arithmetic. Its logical value is always the declared
primitive, including in operations, `raw()` and serialization. Its transparent layout is that of the stored type. Only a
private field under the type's control can have a different representation (ADR 0013).

The domain determines what storage has to hold. The evidence has to hold at every supported pointer width and cannot
come from an opaque callback. The *hull* is the smallest interval containing the domain. For example, `1..=10` excluding
`5` still needs ten discriminants to represent the hull. A range check then suffices to establish a valid discriminant
(ADR 0011, U5), but not to accept `5` as a value of the type.

### Automatic layout preserves width and bits

A field of type `NonZero<u32>` lets `Option` use zero for `None`. For a type that also excludes values above 200,
however, that representation tells the compiler nothing about an upper bound. An array index can still need a bounds
check. An enum whose discriminants cover exactly the hull can carry that extra fact across a function boundary without
adding a field.

An automatic representation can expose spare bit patterns to the compiler without changing a value's size or bits. For a
small common hull an enum can expose every out-of-range pattern, whereas `NonZero` exposes just one. The enum is
preferred where the type controls the field and can construct it without extra work, which takes permission for unsafe
code: the overlay `unsafe`, which no type has by default (ADR 0011). Otherwise, exclusion of zero alone can justify
`NonZero`. Neither representation changes the set of accepted values.

An enum cannot lend the raw integer. A declaration that permits unsafe code and asks for `AsRef` on a small domain
therefore asks for two things that exclude each other. That is an error, and naming the storage resolves it. The case is
different when the build permits unsafe code for a type that did not ask for it (`TYPEKIN_UNSAFE=always_required`, ADR
0011). The author asked only for a borrow, so the declaration contains no conflict, and the person who builds often
cannot edit it. **Such a type keeps its primitive.** An `AsRef` that the type has only by default is no request and
gives way to the enum.

**Q21 — cost of an enum.** The limit is 256 integers in the hull, including holes, for both automatic and explicit
enums. Compiler work grows with the number of discriminants: measured extra release compilation time per `u16` enum rose
from about 3 ms at 256 to 39 ms at 4,096, or from 8 to 132 ms with safe matching. Safe construction can also retain a
lookup-table load where a range check and reinterpretation do not, as in widening a `u8` to a `u32` enum for `1..=200`
on x86-64. In safe output only a declaration that names `enum_storage` pays that cost.

### Other storage is named on the declaration

The automatic rule deliberately stops short of choosing the smallest object. Two applications of the same domain may
have opposite needs: one passes individual values across an interface expecting a particular width, the other stores
millions of optional values in memory. The declaration, unlike the domain, can express which tradeoff is acceptable.

It does so with a storage overlay, a layer that has a say on storage and on nothing else (ADR 0014).
`overlay = [sequential, niche_storage]` reads as what the type is: a sequential number, held with a niche. No role needs
to know about storage, and no storage changes what a role computes. `plain_storage` keeps the primitive, or `NonZero`,
where the automatic rule would choose an enum. `enum_storage` asks for the enum also in safe output.

`narrow_storage` trades layout compatibility for the smallest fixed-width integer of the same signedness that holds the
common hull and is smaller on every target. With the overlay `unsafe` a small hull retains the enum's niches when the
narrow type has spare patterns. Without it the representation is the narrow primitive. For `0..=200` on `u32`, the
difference can be a one-byte rather than a two-byte `Option`.

`niche_storage` trades decoding work for a spare pattern on stable Rust when every width admits zero but excludes some
other value. A reversible encoding maps an excluded value to zero, leaving only nonzero encodings for valid values. For
example, complementing an unsigned value whose maximum is excluded preserves equality but reverses order (ADR 0019).
Smaller arrays of options can benefit from this encoding while sums of plain values pay to decode each element.

The niche choice is not just a saving on paper. In the original measurements, memory-bound scans and writes on arrays of
options sped up by about 1.4–1.9 times across encodings. The common benefit came from fitting more entries into the same
memory, not from making the decoded arithmetic faster. A value with no surrounding `Option` need not see that benefit at
all.

`pattern_storage` expresses a common proper hull of any size without decoding or enumerating it. It depends on unstable
pattern types and unsafe conversions (ADR 0011, U6), so it requires both the `nightly` feature (ADR 0010) and the
overlay `unsafe`: `overlay = [pattern_storage, unsafe]`. Naming the storage does not imply the permission, since the
trust in the domain is a separate statement. Constants of these types lack structural equality for pattern matching.

## Rejected alternatives

- **A separate `storage` key.** One value per declaration cannot conflict. But it is a second way to compose the same
  type beside the overlay list, with its own rules for who may write it and what an omission means. A layer that says
  nothing already expresses the omission.
- **Independent storage flags or `Wrapping<T>` for wrapping arithmetic.** Separate flags can conflict. Coupling the
  field to an operator prevents other layouts even though the operator changes only how a value is computed.
- **A required `NonZero` field or `with = non_zero` as validation.** Both tie the accepted set to a particular
  representation. The same domain can exclude zero with or without a niche.
- **Automatic safe enums, explicit enums up to 4,096 values, or read assumptions alone.** The first two incur the lookup
  or compilation costs in Q21. An assumption on a read provides no niche in memory.
- **Automatic narrowing or encoding.** One changes size and the other changes bits on ordinary values. Shifting an
  entire gap exposes no more than one niche in `NonZero`. Swapping only zero and an excluded value still changes the
  representation and adds a condition to ordinary accesses. Pattern types cannot provide a stable alternative.
- **Layout inferred from `AsRef`.** Adding a borrow would silently change the representation that the declaration
  permits. The borrow decides only where the build, and not the declaration, asked for the enum.

## Consequences

A storage that the domain or the field does not admit is an error. Only primitive storage and unencoded `NonZero` can
lend the raw integer. `Option` size can depend on the domain and on the permission for unsafe code, and so on the build.
So can the default borrow. A small type that permits unsafe code and asks for `AsRef` compiles in every build only with
`plain_storage`.

The domain and the valid bit patterns are distinct parts of the type's contract. At a foreign interface a hole in an
enum's hull violates the domain but is representable. An out-of-hull enum or pattern value, or a zero in `NonZero`, is
undefined behavior even in safe output. Rust's FFI lints do not reliably detect this distinction.
