# ADR 0028: `panic_at`

- Status: Accepted (implemented); amended by ADR 0061 (two levels); the key replaced by the `checked` profile, ADR 0072
- Date: 2026-11-06
- Related: `src/integral/cfg.rs` (`PanicAt`, `settle_panic_at`, `translate`), `src/integral/compute.rs`
  (`Maker::compute`), `src/integral/items.rs` (`_or_err`, `try_of`), `src/integral/conv.rs` (`OperatorOutput`),
  `src/zz_friend.rs` (`Make::try_make`), `src/integral/forward.rs` (the forwards kept below `anything`),
  `src/integral/float.rs` (`Sum`/`Product`), `examples/my_panic_at.rs`, ADR 0010, ADR 0026, ADR 0033

## Context

Generated integral code panics in three ways:

- typekin's own validation (`_or_panic`, `_result_or_panic`, `map`) and `sequential`'s `panic!("operation overflowed")`,
  in every build;
- Rust arithmetic that panics in every build: integer division or remainder by zero (also through `wrapping_div`), and
  `MIN / -1`;
- Rust's `overflow-checks`, which release builds turn off.

The user wanted wrappers whose generated code does not panic.

## Decision

- A wrapper-wide key, `panic_at = anything | arithmetic | overflow | nothing`, names what may still panic. The default
  `anything` is today's expansion.

  | Level        | Still panics             | Reported as `Err(None)`           |
  | ------------ | ------------------------ | --------------------------------- |
  | `arithmetic` | Rust's arithmetic        | `sequential` overflow             |
  | `overflow`   | Rust's `overflow-checks` | also division by zero, `MIN / -1` |
  | `nothing`    | nothing                  | also any overflow (`checked_*`)   |

  Wrapping profiles keep wrapping: only division by zero is theirs to report. Floats never panic in arithmetic.

- Below `anything`, operators (and facet `{Op}Rhs::Output`) return `Result<Output, Option<Raw>>`: `Err(Some(raw))` for a
  result that fails validation, `Err(None)` when there is no result. The error is an `Option` because "div by zero [has]
  no error value", and holds the raw value because an invalid value is not a `Self`. The user chose `Result` over
  `Option`.

- Nothing relies on the domain ("I must NOT rely on `domain`"): every result is validated, so closure proofs and
  `_proven` are off, and `proven` or `prove` is an error. `_within` was off too until 2026-11-28 (below).

- A function never changes its signature with the level: "if `of()` always returned value, it should not start returning
  Result, rather the fn should be omitted". So `of` gives way to `try_of -> Result<Self, Raw>` (the friend `Make` trait
  has `try_make` instead of `make`), `map` is omitted for `try_map`, and `core_int`/`core_float`/`float_math` functions
  returning a validated `Self` are omitted, while `checked_*` and reads stay. `ilog*`, which panic in `core`, are
  omitted where division is checked. Since 2026-12-02 (ADR
  0052) `try_of` and `Make::try_make` exist at `anything` too, beside `of` and `make`.

- **`of` stays for `Within` friends** (2026-11-28). A downstream crate wanted `panic_at = arithmetic` on a counter whose
  `Within` friend (`MaxFailures`, `1..=32`, into `FailureCount(u32)`) is proven at compile time; losing `of` left
  `try_of(max).expect("proven")`, so it dropped `panic_at` instead. At `panic_at = anything` a `Within` friend's value
  is not validated at run time: rustc (or typekin, for a primitive source) proves the source's whole range inside the
  domain, and a failed proof is a compile error. So its `make` has no failure for `of` to report, and `of` keeps its
  signature. The protocol declares a `Within` trait only at these levels, implemented by the `Within` friends with
  `make` through `_within`; `of<T: Within>` calls it. `try_of<T: Make>` still takes every friend and validates each,
  `Within` ones included. `_within` keeps its `debug_assert!`, unreachable under a sound proof like the `NonZero` arm
  after validation.

- `Sum` and `Product` are implemented on the operators' `Result`, folding step by step: "summation of a and b and c
  becomes `((a + b)? + c)?`".

- Assignment operators cannot report failure and are omitted; an explicit `assign_*` is an error. `unsafe` friends and
  `with_blind_trust` construct without validation and are errors (both removed since; see the 2026-11-28 amendment).

- Bitflag's nested `integral = [..]` rejects `panic_at`.

## Rejected alternatives

- **A `panic` flag (`without = panic`) and a `no_panic` profile.** Replaced by levels ("make panic_level an enum, aka a
  config"), so it is not a profile.
- **Level names `lax | domain | core | none`.** The user's first names; the chosen ones say what may still panic, so
  `panic_at = nothing` reads as is.
- **`Option` outputs.** The user switched to `Result` with an `Option` error.
- **Leaving division by zero to Rust at every level.** The premise was that runtime checks are "removed from release
  builds by rustc". That holds for overflow checks, not for integer division by zero, so `overflow` checks it.
- **Changing `of`, `map`, or forwards to return `Result` in place.** Rejected for signature consistency (above).

## Consequences

- Still in the expansion below `anything`: the `NonZero` storage arm after validation (unreachable), compile-time
  layout, literal, and `Within` assertions, and the integer `partial_cmp(..).unwrap()` (infallible).
- `arithmetic` and `overflow` leave Rust's panics in place by design.
- With `error = Name` (ADR 0035) the operators' error is the generated enum instead of `Option<Raw>`: `Invalid(raw)` for
  `Some(raw)`, `Arithmetic` for `None`, in the same size; the branches are unchanged.

## Amendment 2026-11-28: `enforcement` beside `panic_at` (implemented)

ADR 0036 keeps this key as is and adds a second one: `enforcement = lax | invariant | strict` decides who checks a
failure that panics, and when; `panic_at` still decides which failures become `Err`:

- A failure reported as `Err` is always checked by typekin, in every build, whatever `enforcement` says.
- `lax` below `anything` is an error, reported at `enforcement`: every validation there is reported, so `lax` would
  guard nothing.
- `strict` at `nothing` is accepted and expands as `invariant`; at `arithmetic` and `overflow` it adds check-first forms
  for the classes that still panic.
- `with = range` is an error at `nothing`, since `Step::forward`/`backward` cannot return a reported overflow.
- The `unsafe` friend and `with_blind_trust` named in Decision are gone (ADR 0040), and their rejection here with them.
- The `total` level proposed on 2026-11-08 (beyond `strict`) is `panic_at = nothing`.

## Amendment 2026-11-29: `via` friends keep `of` (ADR 0042, implemented)

A friend that is neither a typekin type nor a primitive used to lose `of` below `anything`. Declared
`_(Foo) via Bar -> Within`, it converts into the typekin type `Bar` with `Into` and is proven through `Bar`'s `Within`
proof, so it implements the `Within` trait and keeps `of`, constructing through `_within`. Friends without `via` or
`Within` still go through `try_of` only.
