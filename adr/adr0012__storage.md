# ADR 0012: Integer storage and layout

- Status: Accepted

## Context

A constructor can reject zero, but that does not give `Option<Id>` a spare bit pattern or tell the compiler that
`n / id.raw()` cannot divide by zero. A storage type can carry this information across calls and memory loads. Choosing
the wrong representation, however, can change the wrapper's size, make reads more expensive or invalidate assumptions at
a foreign interface.

## Decision

Choose one representation per wrapper independently of arithmetic policy. Only rewrite a private field under the
wrapper's control (ADR 0013). Construction, conversion and validated results share the same encoding. Operations,
ordering, serialization and `raw()` use the declared primitive value. A transparent wrapper has the size and alignment
of the stored type, which may differ from the declared primitive.

Infer storage from the accepted domain (ADR 0006), not the wider public contract. Check facts at every supported pointer
width. Callbacks cannot justify a representation. The *hull* is the smallest interval enclosing the set; its holes
remain validation's responsibility.

### Automatic storage

Prefer an integer-representation enum for an owned integer field when `unsafe_code = allow` and the hull is identical
across widths, narrower than the primitive's range and small enough. Each integer in the hull, including holes, has its
own discriminant. This preserves the raw bits, makes every out-of-range pattern available as a niche and lets a single
range check establish a valid discriminant (ADR 0011, U5).

**Q21.** Automatic and explicitly requested enums require a hull of at most 256 values. Compiler work depends on the
number of discriminants, including those excluded by validation.

Otherwise use `NonZero` when the domain provably excludes zero at every width, and the primitive when it does not.
`storage = default` selects this rule without considering an enum. `without = non_zero` suppresses the nonzero
representation, never the validation. Packed records establish nonzero storage from their fields (ADR 0029). Bitflag
values keep raw bits by default and admit zero (ADR 0028).

### Explicit tradeoffs

Reject an explicit `storage` choice if the requested representation cannot be used.

- `enum` requests the same bounded hull even under `deny`, accepting the cost of safe construction.
- `narrow` trades layout compatibility for the smallest fixed-width integer of the same signedness that holds the hull
  and is narrower on every target. Under `allow`, a small common hull can use an enum over that integer to preserve
  niches. Under `deny`, a checked cast retains the narrow primitive.
- `pattern` expresses a common proper hull of any size directly in the field type. It needs no decoding, but requires
  `with = nightly` independently of constness (ADR 0010), the compiler's pattern types feature and permission for unsafe
  conversions. Equality is not structural for constant patterns.
- `niche` makes a spare pattern available on stable Rust when the domain admits zero but excludes another value at each
  width. Reversibly map one excluded value to zero and store the encoding in `NonZero`. For example, complementing an
  unsigned value works when its maximum is excluded. The encoding preserves equality but can reverse order, so ordering
  must still follow the logical value (ADR 0019).

A storage refusal during validation takes the same failure path as an invalid input. After a proof, a refused write is
an invariant failure, not an ordinary rejection. Combining the rejection paths also lets the optimizer merge a safe
storage check with validation.

## Evidence

### Construction cost and layout measurements

In x86-64 comparisons at optimization levels `1`, `2`, `3`, `s` and `z`, constructing a `u32` enum for `1..=200` from a
`u8` by matching every discriminant retained a lookup-table load. A range check followed by reinterpretation matched the
hand-written range test. The enum also eliminated redundant bounds and divisor checks in the measured reads.

For the measured `u16` wrappers, the additional release compile time per enum relative to primitive storage was about 3
ms at 256 values, 10 ms at 1,024 and 39 ms at 4,096. Safe matching increased those costs to 8, 24 and 132 ms
respectively.

Narrowing `..=200` on `u32` to a `u8` enum produced a one-byte `Option` compared with two bytes for the narrow
primitive. In the x86-64 benchmarks, encoded niches halved the size of stored options. Memory-bound scan and write
throughput was 1.4–1.9 times the primitive baseline, while some in-cache sums of plain values reached 55–75% of that
baseline.

## Rejected alternatives

- **Separate storage flags or `Wrapping<T>` for wrapping arithmetic.** Flags can conflict. Arithmetic changes how a
  value is computed, not what the field must hold. Making storage depend on an operator precludes other layouts.
- **Require a `NonZero` field or use `with = non_zero` to change validation.** Excluding zero in the domain states the
  invariant once, independently of layout. A callback alone is opaque to the analysis.
- **Automatic safe enums, or explicit enums up to 4,096 values.** The table load and compile costs above outweigh the
  benefit. Read-side assumptions alone, conversely, provide no niche.
- **Narrow or encode by default.** Narrowing changes size. Encoding changes bits and can penalize every read. Shifting
  an entire gap exposes no additional niche. Swapping just zero with one excluded value still breaks raw
  interoperability and costs conditional work on ordinary values. Pattern types are not a stable substitute.
- **Let `AsRef` silently change storage.** A request to borrow should not decide layout. Require an explicit compatible
  representation instead.

## Consequences

Only primitive storage and, under `allow`, unencoded `NonZero` can lend the raw integer (ADR 0011, U7). `Option` size
can depend on the domain and unsafe policy. Document the accepted domain, stored representation and valid bit patterns
where they constrain callers. Rust's FFI lints do not reliably flag transparent wrappers over restricted types. An
out-of-hull enum or pattern value, or zero in nonzero storage, is undefined behavior even under `deny`. A hole inside an
enum's hull is representable but still violates the wrapper's contract.
