# ADR 0024: Target-owned friendship

- Status: Accepted

## Context

Two `u32`-backed types can interpret one sensor sample as different quantities. A global `Into<u32>` would give both the
same number. A threshold used to compare a reading need not even be a valid reading.

## Decision

### Conversion supplies a value, not authority to construct

A sample could supply a calibrated reading to one type and a count of raw pulses to another. Both computations can
return `u32`. Asking the sample for `Into<u32>` cannot distinguish them because the destination in both trait
implementations would be exactly the same type. The missing information is which type is asking.

Friendship belongs to the target. For each source the target chooses one conversion to its **relation** (for example, a
raw integer or an owned string) and grants capabilities that use that conversion. The conversion consumes the source so
an owned buffer can move.

**The declaration says where the value comes from.** A `friend` is a primitive or a type that publishes its values. It
is read through its own raw value, because facts about a source say nothing about the result of an arbitrary conversion.
A `mapped` type is converted by a function of the author's choice, and its result is always validated.

**Only a vouch removes a check.** A `friend` that vouches for its values skips the checks they prove (ADR 0025). One
that does not is treated like a `mapped` type: its value is read, then checked. The compiler knows which of the two
applies. A generated type vouches only where its output may contain `unsafe` code: its author permits that with the
overlay `unsafe`, and the build can overrule the author (ADR 0011). The permission of the target does not count, since
the promise is the source's. Without a vouch everything is checked, and the same declarations compile.

The intermediate value lets the target retain the last word. Calibration may always produce a number even when that
number is outside a particular instrument's operating range. Making the friend responsible for constructing the final
value would either expose its private representation or repeat the target's validation policy.

The conversion is infallible by contract; acceptance of the result belongs to the target. A `Make` friend can therefore
supply an invalid reading. `try_of` reports the target's rejection in either error mode. A friend can also hold a number
that the target's primitive cannot represent. Casting `-255` to `u8` gives `1`, which can even be valid, so the cast
result says nothing about the rejection. For a friend whose values may not fit, `try_of` separates the two cases as a
reporting operator does (ADR 0008): `Some` is a rejected number, and `None` means that the primitive has none. The
declaration decides the error type, never the value or an optional proof. Ordinary `of` panics on rejection, so under
`checked` it is restricted to `Within` friends (ADR 0026). Fallible source conversion belongs to `TryFrom`, outside the
protocol.

A `mapped` function can produce such a number too. If it had to return the target's primitive, its author would have to
cast, and the target would see only the result: 65,536 minutes, cast to `u16`, are a valid `0`. So the function may
return another integer, which the declaration names: `minutes(Duration) -> u64`. The target tests that number before its
own cast and reports it like that of any other friend that may not fit. The declaration has to name the type because it
decides the error type, and a macro cannot see the function's signature. The compiler verifies the named type, and the
target's primitive where none is named.

The same ownership applies to standalone `friend`: the author defines the relation and capabilities together, and each
`mapped` type supplies a value to the author's `of_parts`. Every one of them, including the relation itself, has `Make`.
There is no separate validation result, and no domain against which a `friend` could prove anything.

### How much permission a conversion carries

A threshold outside the operating range can still answer a useful question about a reading. Letting it participate in a
comparison need not allow construction. But allowing addition while forbidding construction would be a weak distinction:
adding a sample to zero can reproduce its value. Basing permission on whether this particular type admits zero would
make a change of domain silently alter the protocol.

Operand rights reflect what the operation can express. `Rel` grants comparison alone and requires `Copy` because
comparison borrows its operands. Arithmetic and bitwise operations can reproduce an operand through an identity, so
`Math` and `Bit` imply `Make` even when the identity itself is outside the domain. Integer `Math` includes `Bit`.
Implicit primitive operands require lossless conversion at every supported pointer width. Construction alone can reject
a wide integer before truncation or accept rounding to a float. Explicit grants add to the target's defaults.

Comparison also explains the stricter conversion rule. A constructor can reject an integer that does not fit. Equality
cannot report that failure, and truncation could make two distinct thresholds compare equal. For the same reason a
`mapped` function that serves comparison or arithmetic must return an integer that always fits. An ordinary conversion
right is therefore neither a comparison right nor a proof about the values a source can hold.

A declaration identifies its protocol by local traits or by a target-specific token on shared traits (ADR 0038). The
token distinguishes protocols but cannot exclude a downstream implementation generic over every token. Default
construction therefore validates, and operator eligibility is local to the target (ADR 0020). A capability alone is
never evidence that validation can be omitted.

## Rejected alternatives

- **`Into` as the default conversion of a `friend`.** An implementation can return a different number than the source
  holds, so nothing the source publishes would apply to it.
- **Rejecting a friend that does not vouch.** By default no generated type would be a friend. The same declaration would
  compile in a build that permits generated `unsafe` code and fail in one that forbids it, where nothing vouches.
- **One key for both.** Whether checks can be skipped would then follow from the presence of a function, not from what
  the author wrote.
- **`CONVERSION(TYPE) -> CAPABILITY`.** It reads as a function returning a capability. `CAPABILITY for TYPE` reads as
  the implementation it generates.
- **Casting whatever integer a `mapped` function returns.** A function that returns a wider integer than its author
  assumed would compile, and nothing in the declaration would show that its value may not fit.
- **Markers, access levels or generated `From` implementations.** Markers supply no conversion. A hierarchy grants
  unrelated rights together. `From` precludes a fallible `TryFrom` for the same pair.
- **Inverse or split capabilities.** A source could determine conversions independently of the targets that use them.
- **Borrowed forwarding or per-capability conversions.** Borrowing can force a copy. Competing conversions leave `of`
  without a unique interpretation.
- **Fallible friend conversion or construction rights from comparison.** The former obscures whether the source or the
  target rejected a value. The latter turns a comparison threshold into a constructor input.
- **Replacement of implicit primitive grants.** Adding a comparison could remove arithmetic granted by the overlay.
- **`try_of` only under `checked`.** Reporting an invalid input would require changing how every operator reports
  failure, even though the caller only needs a fallible constructor.
- **The friend's own number, the nearest representable number, or a required error type for a value that does not
  fit.** The first can make the result larger than the primitive needs, the second can be valid, and the third burdens
  callers that only use `of`.
- **Automatic reverse operations.** They can overlap another target's interpretation. Even a reverse comparison on `u8`
  can make `byte == "5".parse().unwrap()` ambiguous in unrelated code. `primitive_left` is an explicit exception for the
  raw primitive with `Rel`.
- **Separate constructor attributes or protocol switches.** Independent scopes cannot share private traits, and
  disabling a required trait leaves the corresponding grant unusable.

## Consequences

The same input can have distinct meanings at different destinations without global conversions. The caller chooses the
destination and gives up ownership of non-`Copy` inputs. A panic in a conversion is not a target validation error.
