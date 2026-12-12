# ADR 0037: Serde integration

- Status: Accepted (implemented)
- Date: 2026-11-04 (revised 2026-12-02)
- Related: PHILOSOPHY.md "Serde Is an Explicit Call-Site Integration", `typekin-macros/src/zmachinery/zz_lib.rs`
  (`serde_impls`), `typekin-macros/src/integral/impls.rs` (`make_serde`), `typekin-macros/src/text/maker.rs`
  (`make_serde`, `deserialize_body`), `typekin-macros/src/bitflag.rs` (`ekran_serde`, `reject_nested_serde`),
  `typekin-macros/src/zmachinery/zz_methods_bitflag.rs` (`SerdeRepr`), `typekin-macros/src/duration.rs` (`make_serde`,
  `make_serde_module`), `typekin-macros/src/bytes.rs` (`make_serde`), `typekin-macros/src/zmachinery/zz_hex_bytes.rs`,
  `typekin-macros/src/ztests/e2e/test_rt_serde.rs`; ADR 0007, ADR 0017, ADR 0022, ADR 0028, ADR 0029, ADR 0031, ADR
  0035, ADR 0036, ADR 0038

## Context

Wrappers need `Serialize` and `Deserialize`, but typekin wants no runtime dependency, and every ingress must keep the
invariant.

## Decision

- **Per-type opt-in.** `with = serde` on `integral` (and its fixed-profile entry points), `float`, `text`, `packed`,
  `duration`, and `bytes`; the bitflag root takes `serde = auto | name | value`. Standalone `friends` and `tree`
  generate no Serde: a capability protocol or a marker has no canonical representation.
- **No typekin Cargo feature and no Serde dependency.** Generated code names `::serde`; the consuming crate adds `serde`
  itself (without its `derive` feature, which typekin never needs) and puts any `cfg` gating on the macro call.
- **Deserialization is a construction boundary.** It runs every configured validator, and a rejection is `Error::custom`
  with the type's ingress message and the rejected value as context (ADR 0007): `Port: value not in 1..=1023: 0`.
  Serialization writes the existing value and never mutates it.
- **Representations:**
  - integral and float wrappers: the raw number; a `version` type deserializes every raw value, since `supported` is no
    validation (ADR 0017);
  - packed records: the raw integer, validated by the record's callback (unclaimed bits, then each field; ADR 0029);
  - text: `str`, read back from an owned `String`; a `&'static str` text gets `Serialize` only (ADR 0031);
  - duration: the count as a `u64`, plus the `{type}_serde` module for plain `Duration` fields (ADR 0035);
  - bytes: hex text for human-readable formats, a tuple of `N` bytes otherwise (ADR 0036);
  - bitflag (`SerdeRepr`): `auto`, names for human-readable formats and raw bits otherwise, as `bitflags` does; `name`,
    always names; `value`, always raw bits. The key covers both directions and both types: the enum as a declared name
    or its raw value, the value type in the text grammar (`Read | Write | 0x8`) or as its raw bits, validated as the
    value type validates. An unknown name or an undeclared raw value of the enum is rejected
    (`Perm: unknown flag name: X`, `Perm: unknown flag value: 3`), and text that is no names and bits by the value type
    (`PermValue: text not Perm names and hex bits: X`; ADR 0007). A nested `integral = [with = serde]` beside the root
    key is an error ("the bitflag root's `serde = ...` already serializes the value type") (ADR 0028).
- **The impls are typekin's.** Every generated Serde function is `#[inline(always)]`. The item may not derive the Serde
  traits or carry `#[serde(..)]` itself: the shared attribute check rejects them (ADR 0022), so a type cannot hold a
  second, unvalidated `Deserialize`.
- **One impl shell, per-family bodies.** `zz_lib::serde_impls` writes the `Serialize`/`Deserialize` impl headers (text,
  bitflag, duration, bytes); each family writes its own bodies, since what is read, validated, and reported differs per
  family. Under `with = rt` the bodies forward to `rt::serde`, except a text's `Deserialize` and a duration's
  `{type}_serde` module, which stay generated (ADR 0038).

## Rejected alternatives

- **A Cargo feature plus the per-type opt-in.** Narrowed by the user: "The only opt-in is `with = [serde]`. It's
  caller's responsibility to gate the macro call(s) with cfg and to also add the dependency." Dependency policy belongs
  to the consuming crate.
- **Serde for standalone friendship.** It cannot infer a canonical representation.
- **A shared Serde skeleton (`zz_serde.rs`) for the bodies.** It saved 54 caller lines but cost at least 66: net +13
  lines at best (5,049 → 5,062); the −60 estimate it was proposed on was an inference. Dropped because it did not
  shorten the code; only the impl shell is shared.
- **Bitflag modes as three flags (`serde_with_auto`, `serde_with_name`, `serde_with_value`).** Implemented first and
  replaced in `42b03b9` by the key: three mutually exclusive flags spelled one choice and needed their own exclusivity
  check, while a key with a `Named` table makes a second choice a duplicate key.

## Consequences

- Each type opting in needs a direct `serde` dependency in the caller.
- Allocation in Serde backends is outside the no-allocation claim; the generated bodies themselves allocate only where
  the type does (a text's `String`).
- `no_std` works if the caller picks compatible Serde and allocator settings; `bytes` Serde compiles without `alloc` on
  stable.
