# ADR 0061: `panic_at` has two levels

- Status: Accepted; the key `panic_at` replaced by the `checked` profile, ADR 0072
- Date: 2026-12-09
- Related: `typekin-macros/src/integral/cfg.rs` (`PanicAt`, `translate`), `typekin-macros/src/integral/compute.rs`
  (`Maker::reported`, `forward_fails`, the saturating division); amends ADR 0028; ADR 0036, ADR 0037, ADR 0052

## Context

`panic_at` (ADR 0028) had four levels: `anything` (every failure panics), `arithmetic` (validation and `sequential`
overflow report `Err`; division by zero and overflow panic), `overflow` (division reports too; overflow does what
rustc's `overflow-checks` do), and `nothing` (everything reports).

`overflow` returns silently wrong values in release builds. With
`#[typekin::integral(domain = ..=200, panic_at = overflow)] struct Small(u8)`, `200 + 100` panics in debug and is
`Ok(44)` in release: the sum wraps into the domain and passes validation, from a setting meant to avoid panics.
`arithmetic` is a middle ground that is hard to explain: a type that reports invalid results but panics on `/ 0`.

What the lower levels offer that typekin has without them: fallible construction (`try_make`, `try_of` at every level,
ADR 0052; `try_map`) and fallible arithmetic (`checked_*`, ADR 0037). What only `panic_at` offers: `?` on operators, the
reason a result failed (`Err(Some(raw))` invalid, `Err(None)` no result; `checked_*` gives `None` for both), the
`Arithmetic` variant of `error = Name`, and a type whose generated API the compiler guarantees cannot panic, since the
forms that would panic do not exist. Only `nothing` gives that guarantee, and it needs all of the reporting machinery.

## Decision

- `panic_at = anything | nothing`. `arithmetic` and `overflow` are removed (unknown choices of the key).
- `nothing` keeps its meaning: every failure is reported, `int` overflow included (checked arithmetic), every operation
  result is validated, and every function that would have to panic is left out.
- Everything that held "below `anything`" holds at `nothing` (omitted forms, `try_of`, `Within` friends keeping `of`,
  `Sum`/`Product` on the `Result`, `lax` an error, no closure proofs, `range` rejected where a step can overflow).
- `PanicAt::fallible` is the one query; `checks_division` and `checks_overflow`, which told the intermediate levels
  apart, are gone.

## Consequences

- A default type that wants fallible arithmetic uses `checked_*`. A type that must not panic declares
  `panic_at = nothing`.
- Under `panic_at = nothing`, `enforcement = strict` changes nothing for operators: no failure panics.
- The runtime's generated docs (`typekin-rt/src/zz_gen_*.rs`) say "at `panic_at = nothing`".
- Every mention of `arithmetic` or `overflow` levels in earlier ADRs (0028, 0036, 0037, 0042, 0055, and others)
  describes removed behavior.

## Rejected alternatives

- **Drop only `overflow`.** Removes the trap but keeps `arithmetic`, the hard-to-explain middle, and simplifies little.
- **Drop `panic_at` entirely.** Deletes the reporting machinery, but loses the no-panic guarantee and the failure
  reason; a `try_op` returning `Result<T, E>` would have to bring the reason back.
