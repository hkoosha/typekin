# ADR 0008: The `checked` overlay

- Status: Accepted (implemented); the 2026-12-17 revision (the `external` flag on by default): Accepted (implemented)
- Date: 2026-11-06 (revised 2026-12-10; 2026-12-17: the `external` flag on by default, ADR 0041)
- Related: `typekin-macros/src/integral/overlay.rs` (`OverlayKind::Checked`, `OverlaySpec::checked`, `Overlay::checks`),
  `typekin-macros/src/integral/cfg.rs` (`PanicAt`, `PanicAt::fallible`, `translate`, `Cfg::resolve`, `settle_panic_at`,
  `settle_proven`, `settle_step`, `facet_inline_bodies`), `typekin-macros/src/integral/compute.rs` (`Maker::compute`,
  `reported`, `forward_fails`), `typekin-macros/src/integral/items.rs` (`_or_err`, `or_panic_fn`),
  `typekin-macros/src/integral/maker.rs` (`fixed_form`), `typekin-macros/src/integral/friend.rs` (`emitted_trait`),
  `typekin-macros/src/integral/float.rs` (`float_make_clamped`), `typekin-macros/examples/my_panic_at.rs`,
  `typekin-macros/src/ztests/e2e/fx_panic_at.rs`, `typekin-macros/src/ztests/e2e/test_panic_at.rs`; ADR 0005, ADR 0007,
  ADR 0009, ADR 0014, ADR 0016, ADR 0019, ADR 0020, ADR 0021, ADR 0022, ADR 0024, ADR 0025, ADR 0026, ADR 0027, ADR
  0028, ADR 0038, ADR 0041

## Context

Generated integral code panics in three ways:

- typekin's own checks (validation in `_or_panic`, `_result_or_panic`, `map`, and checked overflow of `sequential`), in
  every build;
- Rust arithmetic that panics in every build: integer division or remainder by zero (also through `wrapping_div`), and
  `MIN / -1`;
- Rust's `overflow-checks`, which release builds turn off (ADR 0009).

Fallible construction (`try_make`, `try_map`, `try_of` at every level, ADR 0024) and fallible arithmetic (`checked_*`,
ADR 0021) exist on every type. What they do not give: `?` on operators, the reason a result failed (`checked_*` gives
`None` for an invalid result and for no result alike), and a type whose generated API the compiler guarantees cannot
panic. Users wanted wrappers whose generated code does not panic.

What an operation does on failure belongs with what it computes, and the overlays already decide which operations exist
and how they compute (ADR 0014).

## Decision

- **`checked` is an overlay.** Its row selects no arithmetic, presets nothing, and grants the primitive nothing; it only
  marks the type (`OverlaySpec::checked`). `Cfg::resolve` sets the internal `PanicAt::Nothing` when any listed overlay
  is `checked`, else `PanicAt::Anything`, and every emitter reads that value, never the overlay: `PanicAt::fallible` is
  the one query.

- **It stands beside any overlay, in either order.** `overlay = [sequential, checked]` and
  `overlay = [checked, sequential]` are the same type; `overlay = checked` alone keeps `int`'s arithmetic. Integral and
  float take it (floats accept `int`, `point`, and `checked`). A fixed-overlay macro takes no `overlay`, so a checked
  counter, limit, or saturating type is written with `integral`: `#[typekin::integral(overlay = [counter, checked])]`.
  Bitflag's `integral = [..]` rejects `overlay` ("overlay is selected by this macro", ADR 0028), so it has no checked
  form.

- **Every failure is reported.** `Maker::compute` checks each one: validation, `sequential` and `int` overflow (checked
  arithmetic), division by zero, `MIN / -1`, and a shift by `BITS` or more. Wrapping and saturating overlays keep their
  arithmetic (ADR 0014, ADR 0016): only division by zero is theirs to report. Float arithmetic never panics; float
  results are validated and reported. A failure reported as `Err` is checked by typekin in every build, whatever the
  build's `overflow-checks` (ADR 0009).

- Operators (and `produce` outputs) return `Result<Output, Option<Raw>>` through the private `_or_err(Option<Raw>)`:
  `Err(Some(raw))` for a result that fails validation, `Err(None)` when there is no result. The error is an `Option`
  because a division by zero has no error value, and holds the raw value because an invalid value is not a `Self`. With
  `error = Name` it is the generated enum (`Invalid(raw)`, `Arithmetic`) in the same size (ADR 0007).

  ``` rust
  #[typekin::integral(overlay = checked, domain = 1..=100)]
  struct Percent(u8);

  #[typekin::integral(overlay = checked)]
  struct Count(u8);

  let ninety = Percent::try_make(90).unwrap();
  assert_eq!((ninety + ninety).map(Percent::raw), Err(Some(180))); // invalid result
  assert_eq!((Count::make(1) / Count::make(0)).map(Count::raw), Err(None)); // no result
  assert_eq!((Count::make(u8::MAX) + Count::make(1)).map(Count::raw), Err(None));
  ```

- **A function never changes its signature with the overlay.** A function that would have to panic is left out instead
  (`translate` returns `None` for a form whose output is fixed, ADR 0020):

  - `of` over friends whose `make` can fail; `try_of`, which every type has (ADR 0024), takes every friend;
  - `map` (`try_map` remains);
  - assignment operators; an explicit `with = assign` is an error ("assign cannot report failure; the `checked` overlay
    removes assignment operators", ADR 0020);
  - the `core_*` and `float_math` functions returning a validated `Self` (`checked_*` and reads remain); an explicit
    `with = float_math` is an error;
  - `ilog*`, which panic in `core`, where division is checked;
  - float `make_clamped`, which panics on NaN (ADR 0027).

- `with = default_or_panic` is an error ("panics when validation rejects the default"), and so is the `step` overlay
  where a step can fail (`int` and `sequential` arithmetic, and wrapping arithmetic on a validated type), since
  `Step::forward` cannot return a reported failure (`settle_step`, ADR 0014, ADR 0019).

- **`of` stays for `Within` friends**, `via` friends included (ADR 0025, ADR 0026). Their values are proven inside the
  domain at compile time, so their `make` has no failure to report and `of` keeps its signature. The protocol then
  declares a `Within` trait (`emitted_trait`), implemented by those friends with a `make` that builds through `_within`;
  `of<T: Within>` calls it, while `Make` has `try_make` alone and `try_of<T: Make>` validates every friend. `_within`
  keeps its `debug_assert!`, unreachable under a sound proof.

- **Nothing relies on the domain.** Every operation result is validated: closure proofs and `_proven` are off, and
  `proven` or `prove` is an error ("the `checked` overlay validates every result and takes no `prove`", ADR 0005). The
  exception is a `saturating` result, which is never invalid (ADR 0016).

- `Sum` and `Product` are implemented on the operators' `Result`, folding step by step: a sum of `a`, `b`, `c` is
  `((a + b)? + c)?`.

- Diagnostics name "the `checked` overlay", the setting the user wrote.

## Rejected alternatives

- **A wrapper-wide key, `panic_at = anything | nothing`.** Implemented first and replaced by the overlay (`e6dc8ea`): it
  was the one key besides the overlays that shaped what operations do on failure, while overlays already decide which
  operations exist and how they compute. Keeping it beside the overlay would give one setting two spellings;
  `panic_at = …` is an unknown attribute in every family. Its levels were first named `lax | domain | core | none`; the
  later names said what may still panic.

- **The intermediate levels `arithmetic` and `overflow`** (`panic_at = anything | arithmetic | overflow | nothing`).
  Implemented first and removed (`4e43d51`):

  +--------------+--------------------------+-----------------------------------+
  | Level        | Still panics             | Reported as `Err(None)`           |
  +==============+==========================+===================================+
  | `arithmetic` | Rust's arithmetic        | `sequential` overflow             |
  +--------------+--------------------------+-----------------------------------+
  | `overflow`   | Rust's `overflow-checks` | also division by zero, `MIN / -1` |
  +--------------+--------------------------+-----------------------------------+

  `overflow` returns silently wrong values in release builds. With
  `#[typekin::integral(domain = ..=200, panic_at = overflow)] struct Small(u8)`, `200 + 100` panics in debug and is
  `Ok(44)` in release: the sum wraps into the domain and passes validation, from a setting meant to avoid panics.
  `arithmetic` is a middle ground that is hard to explain: a type that reports invalid results but panics on `/ 0`.
  Neither gives the no-panic guarantee, and what they offer short of it, fallible construction and arithmetic, exists on
  every type (`try_*`, `checked_*`). Dropping only `overflow` would have kept `arithmetic`, the hard-to-explain middle,
  and simplified little.

- **A `#[typekin::checked]` entry point.** Every other overlay would then need a checked twin.

- **A `panic` flag (`without = panic`).** Flags turn generated items on and off (ADR 0022); this setting changes what
  every fallible operation returns, which is an overlay's to decide.

- **No checked form at all.** Deletes the reporting machinery, but loses the no-panic guarantee and the failure reason;
  a `try_op` returning `Result<T, E>` would have to bring the reason back.

- **Leaving division by zero to Rust where failures are reported.** It rested on the premise that runtime checks are
  removed from release builds by rustc, which holds for overflow checks, not for integer division by zero.

- **`Option` outputs.** `Result` with an `Option` error keeps the reason.

- **Changing `of`, `map`, or forwards to return `Result` in place.** A signature that depends on the overlay breaks
  callers when the overlay list changes; the form is omitted instead, and its fallible twin is always there.

- **Losing `of` for `Within` friends.** A downstream crate wanted fallible arithmetic on a counter whose `Within` friend
  (`MaxFailures`, `1..=32`, into `FailureCount(u32)`) is proven at compile time; without `of` it was left with
  `try_of(max).expect("proven")` and gave up reporting failures instead.

## Consequences

- A type whose generated API must not panic lists `checked` among its overlays; a type that wants fallible arithmetic
  beside panicking operators uses `checked_*` and keeps `T`-returning operators.
- Still in the expansion under `checked`, and unreachable: the `NonZero` storage arm after validation, compile-time
  layout, literal, and `Within` assertions, `_within`'s `debug_assert!`, and the integer `partial_cmp(..).unwrap()`
  (infallible).
- The facet traits' default bodies assume a type that may panic; under `checked` the generated bodies stay inline
  (`facet_inline_bodies`), and the facet crate's `Map` is not implemented (ADR 0038). Revised 2026-12-17: the `external` flag is on
  by default (ADR 0041), so this holds for every `checked` type without `without = external`.
- `PanicAt` stays as the internal value every emitter reads; no code branches on the overlay itself, so a new emitter
  asks `translate` (ADR 0020).
