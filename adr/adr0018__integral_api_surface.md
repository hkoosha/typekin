# ADR 0018: Numeric construction, raw access and conversions

- Status: Accepted

## Context

Numeric wrappers need to interoperate with primitives while keeping storage private and enforcing validation.
Construction checks input validity, observation exposes the logical value, and conversion depends on whether the
destination can represent that value exactly.

## Decision

### Construction and transformation

`try_make(raw)` validates and returns `Result<Self, Raw>`, preserving a rejected input unless a named error carries it
instead (ADR 0007). Reserve `make(raw) -> Self` for wrappers without validation. Parsing first reads the primitive and
then applies the same validation. Construction from another type uses the friend contract of ADR 0024, not an implicit
conversion from the primitive.

Where the role permits mapping, `map` and `try_map` apply a closure to the raw value and validate its output once. The
former panics on rejection; the latter returns the same result as `try_make`. For example, if 1 is forbidden, adding 1
then 2 to a wrapped zero fails at the first addition. The expression `x.try_map(|n| n + 1 + 2)` validates only the final
value, 3. Each operator must independently return a valid value (ADR 0020).

Treat `#[derive(Default)]` as a request for the primitive default, not for a default storage bit pattern. Require zero
(`+0.0` for floats) to be valid at every width without relying on callbacks. For callback validation,
`with = default_or_panic` explicitly accepts a runtime check and panic instead. It is incompatible with a domain that
excludes zero or with `checked`.

### Observation

Every single-field wrapper exposes an inherent `raw()` under that name. Numeric wrappers return the logical primitive by
value even when storage is encoded or narrower. The same convention returns a static string slice by value and borrows
`&str` from owned text. This gives other wrappers one unambiguous read in every expansion mode, including on compiler
baselines that support constant reads but not constant trait calls.

Named primitive methods keep the primitive's meaning, not the overlay's arithmetic. Validate every wrapper they return.
Never forward unsafe primitive operations or expose unchecked mutation. Unsigned part access counts from the least
significant end independently of byte order: `word0()` of `0xa1b2_c3d4u32` is `0xc3d4`.

### Conversions out

Implement `From<W>` on a primitive target only if it represents every possible source value exactly. Decide this per
pointer width. For a private field, known bounds of the published API domain can justify a conversion: a `u128` digit in
`0..=9` fits in `u8`, `i8` and `f32`. Do not narrow that promise using `refine` (ADR 0006). For a visible field or
unavailable bounds, use the full primitive range. Float exactness follows ADR 0004.

For other targets use `TryFrom<W>` with error `()`, never a truncating conversion. The named `into_*` and `try_into_*`
methods expose the same distinction, with fallible spelling also available for lossless targets. Rust supplies `Into`
and `TryInto` from the target-side traits.

## Rejected alternatives

- **Validate only at the end of an operator chain.** An operator cannot know whether its output is the final value. A
  separate accumulator adds a type where mapping already provides a boundary.
- **Optional, renamed or restricted raw access.** Consumers would need a second stable access path. Hiding the number is
  not an invariant that conversions, formatting and serialization can enforce.
- **Use `Into` or a facet trait for raw reads.** Multiple targets make the raw type ambiguous, conversion may consume an
  owner, and requiring a trait call would exclude compiler baselines that permit only inherent constant reads.
- **Implement only `Into` and `TryInto`.** This prevents `u8::from(x)` and `u8::try_from(x)` without gaining any
  conversion.
- **Expose signed parts or duplicate high and low halves.** Two's-complement fragments look like numeric decomposition,
  and half names duplicate indexed parts.

## Consequences

Callers can inspect the logical value without acquiring mutable access to storage. Rust supplies an infallible `TryFrom`
for each generated `From` pair, so a caller providing a different conversion must opt out of the lossless group. At a
given `konst` level, inline and shared implementations support the same constant reads (ADR 0041).
