# ADR 0027: `Rescale` friends and clamping constructors

- Status: Accepted (implemented); the 2026-12-17 revision (sources read through `IntKin`, the engine in
  `typekin-proof`): Accepted (implemented)
- Date: 2026-11-29 (revised 2026-12-12; 2026-12-14: unvouched sources clamped; 2026-12-17: wrapper sources read through
  the `typekin-proof` traits, the engine compiled once; overlays' settings instead of preset flags)
- Related: `typekin-macros/src/integral/rescale.rs` (`plan_rescale`, `rescale_make`, `rescale_source_hull`),
  `typekin-macros/src/integral/rescale_const.rs` (`__typekin_rescale`, `__typekin_rescale_muldiv`,
  `__typekin_rescale_divide`, `__typekin_rescale_hull`), `typekin-macros/src/zmachinery/zz_friend.rs`
  (`Capability::Rescale`), `typekin-macros/src/integral/items.rs` (`make_make_clamped`, `make_from_f64_clamped`,
  `clamp_hulls`), `typekin-macros/src/integral/float.rs` (`float_make_clamped`), `typekin-macros/src/domain/float.rs`
  (`ResolvedFloatDomain::interval`), `typekin-macros/src/integral/cfg.rs` (`Round`),
  `typekin-macros/src/integral/flags.rs` (`CLAMPED`, `NOMINAL_OFF`), `typekin-macros/src/bitflag.rs`
  (`override_nested`), `typekin-macros/examples/my_rescale.rs`, `typekin-macros/src/ztests/e2e/asm_case_facet_int.rs`,
  `xscript/rescale_bench/bench.py`; ADR 0004, ADR 0006, ADR 0007, ADR 0008, ADR 0010, ADR 0011, ADR 0012, ADR 0014, ADR
  0016, ADR 0019, ADR 0022, ADR 0023, ADR 0024, ADR 0025, ADR 0026, ADR 0028, ADR 0029, ADR 0038, ADR 0041

## Context

Bounded integers often hold one quantity on different scales: a colour channel `0..=255`, a percentage `0..=100`.
Consumers convert by hand (`((v * 100 + 127) / 255) as u8`, then `try_make(..).expect(..)`), which is easy to get wrong
(intermediate overflow, rounding direction) and leaves an unproven `expect`. The same code clamps by hand
(`try_make(x.clamp(0.0, 100.0) as u8).ok()`), restating the domain.

Typekin already knows both hulls where they matter: a target's domain at expansion, a primitive's range at expansion,
and a typekin wrapper's API domain through the domain it publishes (`IntKin`; ADR 0026).

## Decision

### `Rescale`

``` rust
#[typekin::integral(domain = 0..=100)]
pub struct Percent(u8);

// No domain: the target's hull is all of `u8`.
#[typekin::integral(friend = _(Percent) -> Rescale)]
pub struct Channel(u8);

let full = Channel::rescale(Percent::try_make(100).unwrap()); // 255
```

- **A capability.** `friend = _(Source) -> Rescale` (also in lists and beside other capabilities) generates
  `Target::rescale(source) -> Target`, which maps the source's hull `[a, b]` linearly onto the target's `[c, d]`:
  `c + (v - a) * (d - c) / (b - a)`, rounded. It dispatches through a protocol trait (`Rescale`, sealed like the others,
  ADR 0024) whose `make` consumes the friend; it does not use the seal conversion, so the target's own primitive may be
  a `Rescale` friend beside its built-in `Rel`/`Math` friendship. A friend holding only `Rescale` gets the rescaled
  value as its seal conversion too, since it declares no other.
- **Hulls.** Both sides must be one interval at every pointer width (a form whose pieces hold exactly `span + 1`
  members; `__typekin_rescale_hull` decides it, at expansion and in generated constants alike):
  - the target's accepted validation (its raw type without a domain), decided at expansion; a single value is allowed
    (everything maps onto it). Otherwise the capability is an error:
    `` `Rescale` maps onto one interval, but the domain is not one interval `` (or the cause: callbacks, no form, an
    empty width);
  - a primitive source's whole type, at expansion (`usize`/`isize` per pointer width);
  - a wrapper source's published API form (`<Source as ::typekin::proof::IntKin>::DOMAIN.form()`, ADR 0026) at the
    compiled width, in an associated constant `__TYPEKIN_RESCALE_{n}` that also holds the target's hull. It fails to
    compile, in ADR 0007's format, where the source publishes no form (callbacks, …: its own `no_form()` reason), has
    holes, or holds a single value (no scale):
    `cannot rescale Sparse onto Percent: the domain of Sparse is not one interval`. Non-generic targets force it during
    `cargo check` (`const _`). Generic ones do too, with a free `const _` of the same value, where the source names none
    of their parameters (nor `Self`), and otherwise where `make` is instantiated, as `Within` proofs.
- **Arithmetic.** Exact for every integer type up to `u128`/`i128`: values travel as two's-complement bits in a `u128`,
  distances are `wrapping_sub`, and `offset * target_span / source_span` (offset at most the source span, so the
  quotient at most the target span) multiplies in a `u128` where both spans fit 64 bits and otherwise divides the
  256-bit product in two 64-bit digits, the divisor shifted until its top bit is set, each digit estimated from the
  divisor's high half and corrected at most twice (Knuth's algorithm D; `__typekin_rescale_divide`). The branch depends
  on constants only, so one path remains, and the helpers are `#[inline(always)]`, so the facet crate's copy sees the
  caller's constants as the inline one does. Nothing in the map can panic (wrapping or bounded operations, divisors that
  are nonzero constants). Where the target's storage tests its hull on release writes (enum storage, and plain narrow
  storage under `unsafe_code = deny`; ADR 0012), its `make` clamps the map's steps to the target's span, which they
  never exceed: the clamp shows the optimizer that the result lies in the hull, so the range test and its panic fold
  away. Other storage has no such test to remove (narrow storage's enum and pattern storage test only in debug builds)
  and keeps the map alone (see Evidence). `u64 → u8` never overflows, and `u128`/`i128` sources and targets are
  supported.
- **Unvouched sources.** The map assumes the source's value lies in its published hull, which only a vouched source
  promises (`DOMAIN.is_vouched()`, ADR 0026). An unvouched wrapper source (`unsafe_code = deny`, or a hand-written impl
  without `unsafe`) has its mapped value clamped to the target's hull, so `rescale` stays valid and never panics;
  vouched sources keep the bare map unless the storage already clamps (above).
- **Rounding.** `round = half_away | floor | ceil`, default `half_away`, in the target's values: a tie rounds away from
  zero (down below zero), `floor` toward negative infinity, `ceil` toward positive infinity. It is a wrapper-wide key (a
  `Key` row, a `WrapperWide` field) applying to every `Rescale` friend of the type: the friend grammar has no per-friend
  keys, and one scale convention per type is the common case. `round` without a `Rescale` friend is an error at the key.
- **Construction.** Through `_rescaled`, which skips validation behind a `debug_assert!`
  (`typekin rescale proof violated`), on the storage path (ADR 0012), and the "Cannot fail validation" doc line on
  `rescale` and on each friend's `make`, naming the hull it maps from. `rescale` exists with and without `checked`
  (nothing can fail; ADR 0008), is `#[track_caller]` only where the storage's write test can panic (ADR 0019), and is
  `const` exactly where `of` is (`konst = nightly`: it calls the protocol trait; ADR 0010). It has no `try_make`
  counterpart (ADR 0024).
- **One engine** (revised 2026-12-17). The map and the hull check live in `typekin-proof` (module `rescale`), compiled
  once and called by every target in every expansion mode (ADR 0041) and by `typekin-macros` at expansion; no expansion
  carries engine text. Until 2026-12-17 they were `integral/rescale_const.rs`, emitted with their items private into
  each target (the hull only where a source is a wrapper), and a `facet` target imported them from `facet::rescale` (ADR
  0038).

### `Rescale` and the rest of the configuration

- `refine` on the target is an error: rescaling onto the accepted hull would change every result when `refine` widens,
  the scale `refine` promises to keep (ADR 0006); onto the API hull it would be unsound without validation.
- A source's hull is its API domain (`domain`, not `refine`), which holds every value it can hold, so a refined source
  is sound.
- Floats: a float target rejects the capability, and a float source, primitive or a wrapper publishing a `FloatDomain`,
  is an error (`` `Rescale` supports integer sources only ``). A linear map rounds in floating point, and typekin
  computes a float only where the conversion is exact (ADR 0004).
- The bitflag root rejects it (`` `Rescale` belongs in the nested `integral = [...]` friend list ``); its value types
  take it there (ADR 0028). Text knows no such capability.
- An explicit conversion beside `Rescale` is an error
  (`` `Rescale` converts through the source's raw value; write `_(Source)` ``), as beside `Within`; `via Type` is
  accepted (ADR 0025), converting with `Into` and reading `Type`'s hull. `_(Self)`, the type's own name, and `via` the
  target are errors (`a type rescales onto itself unchanged; …`).
- `Rescale` implies nothing: in particular no `Make`, since `of` would cast the source, not scale it.

### Clamping constructors

- **`make_clamped(raw) -> Self`** on integers and floats: `raw` itself where valid, else the nearer end of the accepted
  domain's hull, built without validation behind a `debug_assert!` (`typekin clamp violated`). The clamp compares only
  against ends that are not the raw type's own, with per-width bodies where the hull differs (`usize`).
- **`from_f64_clamped(value: f64) -> Option<Self>`** on integers: rounded half away from zero (exactly, without
  `f64::round`, so `no_std` works: the whole part through `i64` below `2^52` in magnitude, already whole above), then
  cast (saturating), then clamped; `None` only for NaN, so the infinities clamp to the ends. It always rounds half away
  from zero; `round` governs `Rescale` only.
- **Where.** The accepted domain (`refine` where written: clamping into the values the type accepts) is one interval at
  every pointer width (`ValidationCfg::interval_hulls`). Not with holes, `valid` callbacks, no domain, or a width where
  the domain is empty: there they are dropped silently. An absent clamp has a reason in the domain's shape, not a gap in
  typekin's knowledge, so it is no error. `nominal` turns them off (`NOMINAL_OFF`), and so do circular overlays (no
  linear order); bitflag value types have none (a set of flags has no nearest value; `override_nested` clears them, ADR
  0028); packed records keep only the integral core and have none (ADR 0029).
- **No flags.** Whether they exist is the overlay's and the domain's alone (ADR 0014): `fn_make_clamped` and
  `fn_from_f64_clamped` are settings only overlays have a say about, on unless the last overlay with a say turns them
  off, and no `with` or `without` names them. So every type that can have them does, like `MIN`/`MAX`.
  `from_f64_clamped` is integer-only.
- **Floats.** `make_clamped(raw: fNN) -> Self` where the domain's numbers are one interval and NaN is not a member
  (`ResolvedFloatDomain::interval`: every breakpoint candidate between the extremes is a member, both zeros included),
  clamping to `MIN`/`MAX` (`0.0..1.0` clamps `1.0` to its predecessor; an infinite end clamps nothing). NaN has no
  nearest value: it panics with the ingress message (`Unit: value not in 0.0..=1.0`), checked in every build
  (`Check::Guarded` with the NaN test), the rest only with debug assertions. Since it can panic, the `checked` overlay
  leaves it out (ADR 0008).
- **Constness and attributes.** Both are `const` at `konst = stable` (the value group, as `next`) and stay `const` under
  `konst = read`, since they call no user code (ADR 0010). `#[must_use]` and `#[track_caller]` follow the shared rule
  (ADR 0019): the integer forms can panic only in the storage's write test; float `make_clamped` always tracks.
- **Shared with `saturating`.** The clamp statement and the hull ends are the ones the `saturating` overlay uses for its
  results (ADR 0016).

## Evidence

- **Assembly** (ADR 0040; `typekin-macros/src/ztests/e2e/asm_case_facet_int.rs`, rows `RESCALE_OPERATIONS` and
  `RESCALE_UNCLAMPED_OPERATIONS`, tests `test_facet_asm.rs` `*_rescale_*asm_*` and `test_cross_asm.rs`
  `optimized_rescale_aarch64_*`):
  - `Gauge(u8)` (`..=200`, `unsafe_code = allow`, so vouched and unclamped) onto `u8` (`..=100`) and onto a `u128`, the
    `facet` target against the inline one, match at opt-levels 1, s, and z on x86-64 and at 3 and z on AArch64, and are not
    longer at 2 and 3 on x86-64 (the same instructions; LLVM schedules the inline copy's quotient one `mov` longer, as
    it inlines the helpers in another order). Without `#[inline(always)]` on `muldiv` and `wide` both rows differ at 1,
    s, and z (the `facet` target calls `muldiv`).
  - The enum-storage target (`unsafe_code = allow`) matches the primitive-storage target's map followed by `.min(100)`
    at the same levels. Without the clamp it keeps `cmp $0x65; jae` and a panic call: 25 instructions against 21 at 2
    and 3.
  - The primitive-storage target differs from that clamped map at 3 and s (`Expect::DiffEach`): it has no clamp, and
    keeps 18 instructions at 2 and 3; a clamp in every target (it was first in the shared map) makes it 21, a `cmp` and
    a `cmov`, and the two then match.
  - The inline map against hand-written arithmetic of the same map (`raw_rescale_written`: the `u128` product by 100,
    its quotient and remainder by 200, and one step more where the remainder is at least the rest; row
    `RESCALE_WRITTEN_OPERATIONS`, tests `*_rescale_written_asm_*` and `optimized_rescale_written_aarch64_*`):
    `GaugeHalf`'s map matches at opt-levels 1, 2, and 3 on x86-64 and at 3 and z on AArch64, and differs at 0. At s and
    z the two have the same instructions in another order and other registers, so those levels compare counts
    (`assert_not_longer`; the map 17 against 18 at s, 17 each at z; counted with `xscript/asm_probe_count/count.py` on
    the fixture crates, rustc 1.102.0-nightly (fb83c26bd 2026-12-12), `x86_64-unknown-linux-gnu`, the fixtures' release
    overlay). Written as the quotient plus the round-up `bool` instead of a `match`, the hand-written code was one `mov`
    shorter at 2 and 3 (LLVM schedules the map's inlined layers differently). Negative control: with `#[inline(never)]`
    on `muldiv` and `wide` the row fails at 1, 2, 3, s, and z (the map calls `muldiv`); removing their
    `#[inline(always)]` alone does not, as the inline copy lies in the caller's crate, where LLVM inlines them anyway.

- **Run time.** `xscript/rescale_bench/bench.py` (opt-level 3, one codegen unit, 20 000 000 calls per probe over the
  whole source hull, the least of 5 runs; probes in its docstring), before `3a7f03d` (bit-by-bit division, no clamp),
  with the clamp in the shared map (every target), and after (the clamp only where storage tests a range); rustc
  1.102.0-nightly (cb1dc3302 2026-12-11), x86-64 Linux:

  +---------------+----------------+-------------------+---------------+
  | probe         | ns/call before | clamp everywhere  | ns/call after |
  +===============+================+===================+===============+
  | `narrow`      | 1.62           | 1.61              | 1.65          |
  +---------------+----------------+-------------------+---------------+
  | `enum`        | 1.62           | 1.75              | 1.61          |
  +---------------+----------------+-------------------+---------------+
  | `wide_target` | 192.27         | 6.15              | 6.21          |
  +---------------+----------------+-------------------+---------------+
  | `wide_source` | 208.68         | 2.19              | 2.16          |
  +---------------+----------------+-------------------+---------------+
  | `u64_source`  | 183.73         | 2.03              | 2.06          |
  +---------------+----------------+-------------------+---------------+

  A span of 64 bits or more now costs a few multiplications by constants instead of a 128-step loop (30 to 95 times
  faster). `narrow` compiles to the same 18 instructions before and after, so differences below 0.1 ns in the narrow
  probes are code layout. The clamp trades enum storage's never-taken branch and its panic path for a `cmov`: 1.75 ns
  against 1.62 in one build, 1.61 in the final one. A clamp in every target would only add that `cmov` to primitive
  storage (18 to 21 instructions) with nothing to remove, so only storage that tests a range clamps.

## Rejected alternatives

- **A per-friend rounding syntax** (`-> Rescale(floor)` or a capability per mode). New grammar for a rare need;
  capabilities name permissions, not arithmetic options.
- **`Rescale` implying `Make`.** `of(channel)` would cast `200` to a percent `200`, the opposite of the friendship's
  meaning.
- **Mapping onto `refine`'s hull, or the API hull with validation.** The first changes results when `refine` widens; the
  second can panic on an infallible path.
- **Rejecting 128-bit spans.** A 256-bit division costs two digit divisions by constants only where a span exceeds 64
  bits, decided by constants; every other case multiplies in a `u128`.
- **Float rounding (`f64` arithmetic) for the map.** Inexact beyond 53 bits.
- **Float calculations in proofs (float `Rescale`).** Integer ↔ float and float → float hull maps computed in `f64`, and
  float → integer through the target's `round`, as considered on 2026-12-17 once float wrappers publish a `FloatDomain`.
  Correct float arithmetic for every use case at once is too hard to get right; floats are stored and validated, never
  computed into another float (ADR 0004).
- **The engine emitted into every target, or rendered into the facet crate as `facet::rescale`** (until 2026-12-17;
  superseded). Duplicated text and compile cost per target; `typekin-proof` holds one compiled copy (ADR 0026).
- **A single-value source.** It has no scale to map from; a single-value target is accepted (a constant map).
- **Clamping opt-in.** Clamping is wanted wherever the domain is one interval.
- **User flags for the clamping constructors** (`fn_make_clamped`, `fn_from_f64_clamped`; on by default, `without`
  removing one, an explicit `with` an error where the domain is no interval). Overlays decide which items a type has,
  not one flag per item (ADR 0022), and the explicit-request errors had nothing left to check.
- **An error where the domain is no interval.** Every holey domain would then have to opt out.
- **Float `make_clamped` returning `Option`.** A different signature from the integer form for the one input that is a
  bug in practice; `of` already panics on NaN.
- **Mapping NaN to an end.** Arbitrary, and hides the bug.

## Consequences

- Every integral and float wrapper whose accepted domain is one interval has `make_clamped` (integers also
  `from_f64_clamped`), unless its overlay is `nominal` or circular (or, on a float, `checked`); bitflag value types and
  packed records have none. A user item of the same name conflicts and is renamed.
- A wrong hull proof or a wrong map stores an invalid value in release builds (undefined behavior under
  `unsafe_code = allow`, ADR 0011), as for `Within`; the `debug_assert!`s, the exhaustive 8-bit e2e sweeps against an
  `f64` reference, the wide boundary tests, and the 256-bit division sweep guard it.
- Tests: `typekin-macros/src/ztests/e2e/test_rescale.rs` (each rounding mode over every 8-bit source value, unsigned and
  signed, primitive and wrapper sources; `u64`, `i64`, `u128`, `i128`, `usize` sources; a `u128` target; `via`, `Within`
  beside `Rescale`, a generic target, a bitflag value, `checked`), `typekin-macros/src/ztests/e2e/test_clamped.rs` (both
  ends, `refine`, `checked`, constness, NaN and infinities, floats, absence on holes, callbacks, no domain, `nominal`,
  circular, bitflag values, a checked float), compile-fail cases in `typekin-macros/src/ztests/e2e/fx_compile_fail.rs`
  (a source with holes, of one value, no `Make`, a generic target), and the diagnostics, tokens, and arithmetic in
  `typekin-macros/src/ztests/unit/t_integral_rescale.rs`.
