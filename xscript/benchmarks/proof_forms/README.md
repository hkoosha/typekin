# Compile time of proof forms

A `Within` or `Rescale` friend needs a proof: does every value of the source fit the target? rustc answers it while
compiling, from a list of pieces that the macro writes into the expansion, the *form*. A piece is a range with a step:
the even `u16` values are one piece, `0..=65534` with step 2.

This benchmark asks what three ways of writing that list cost **at compile time**. The list is never read at runtime;
see [Runtime](#runtime).

## Revisions

| Name | Commit | The form |
| --- | --- | --- |
| tuples | `237a7de` | Tuples, with one step for the whole form. |
| fields | `756dd14` | Named fields. Each piece has its own step, but the macro still writes one piece per residue class. |
| joined | `20bce4b` | As `fields`, but the macro joins classes, and a proof computes each target remainder once. |

"Joined" means that `mul(2) | mul(3)` is two pieces, step 2 from 0 and step 6 from 3, and not the four classes 0, 2, 3
and 4 modulo 6. Joined pieces never overlap.

## Results

Measured on 2026-12-24, on an AMD Ryzen 9 9950X3D2 with `rustc 1.103.0-nightly (9431e4e32 2026-12-23)`. Seconds of
`cargo check`, the best of 10; the change is `joined` against `tuples`.

| Case             | tuples | fields | joined | Change |
| ---------------- | ------ | ------ | ------ | ------ |
| `u32v100`        | 2.272  | 2.272  | 2.278  | +0.3%  |
| `within100`      | 2.501  | 2.497  | 2.494  | -0.3%  |
| `mul60`          | 1.341  | 1.347  | 1.345  | +0.3%  |
| `lens60`         | 1.447  | 1.462  | 1.476  | +2.0%  |
| `intervals200`   | 0.401  | 0.416  | 0.417  | +4.0%  |
| `closure20prove` | 0.453  | 0.459  | 0.462  | +2.0%  |
| `stepwithin100`  | 3.529  | 3.869  | 3.774  | +6.9%  |
| `steprescale20`  | 0.545  | 4.155  | 0.490  | -10.1% |

Bytes of the expanded crate:

| Case             | tuples   | fields   | joined   |
| ---------------- | -------- | -------- | -------- |
| `u32v100`        | 10364457 | 10359857 | 10359857 |
| `within100`      | 10986385 | 10982235 | 10982235 |
| `mul60`          | 6103875  | 6102135  | 6102135  |
| `lens60`         | 5798215  | 5839405  | 5827165  |
| `intervals200`   | 2318696  | 2322256  | 2322256  |
| `closure20prove` | 1961805  | 1961395  | 1961395  |
| `stepwithin100`  | 10551486 | 11116957 | 10770457 |
| `steprescale20`  | 2367614  | 2370761  | 2344638  |

What they say:

- **Plain ranges cost the same** in all three (`u32v100`, `within100`).
- **`fields` made one case 7.6 times slower.** The source of `steprescale20` has 256 classes, and each was checked
  against all 256. Joined, they are the single range `0..=65000`.
- **`stepwithin100` still costs 7% more than `tuples`**, about 2.5 ms per type. 0.15 s of the 0.25 s is macro expansion
  (1.919 s to 2.067 s). It takes dozens of classes to see it.

### Versions that were rejected

Two steps on the way to `joined`, on `stepwithin100`. They were never committed, so they cannot be measured again.

| Version | `check` s | `macro_expand_crate` s |
| --- | --- | --- |
| Tries every start with every divisor of the modulus | 4.940 | 3.086 |
| Looks for the last start first | 4.082 | 2.222 |
| Also skips steps with a missing class, and computes target remainders once (`joined`) | 3.774 | 2.067 |

Joining is cheap only because most attempts end before any lookup. Measure `stepwithin100` again after a change to
`Form::data`.

## Cases

Each case is a library crate with many declarations. All but the last two are described in
[`macro_cost_bench.py`](../../macro_cost_bench.py).

| Case | Declarations | Looks at |
| --- | --- | --- |
| `u32v100` | 100 plain ranges | No proof between types |
| `within100` | 100 `Within` friends of plain ranges | One piece against one piece |
| `mul60` | 60 `mul(3)` with an upper bound | One stepped piece |
| `lens60` | 60 unions of `rem_euclid(1000)` and `abs_diff` | A large modulus |
| `intervals200` | 10 unions of 200 ranges | Many pieces without a step |
| `closure20prove` | 20 types with `prove = [..]` | Operator proofs |
| `stepwithin100` | 100 `Within` friends, 30 to 49 classes modulo 60 | Many classes that do not all join |
| `steprescale20` | 20 `Rescale` friends of a source with 256 classes modulo 256 | Many classes that join into one range |

## Run it

```sh
# The three revisions above.
python3 xscript/benchmarks/proof_forms/bench.py

# This checkout against the last measured commit, on the stepped cases.
python3 xscript/benchmarks/proof_forms/bench.py --revs 20bce4b worktree --cases stepwithin100 steprescale20
```

The script takes each revision with `git archive`, writes the crates under `target/proof_forms_bench/`, and builds the
dependencies once, untimed. A sample is one `cargo rustc --profile check` of the crate after touching its `lib.rs`, with
incremental compilation off. The table shows the least time per column, and the change against the first revision.

The numbers above come from the same cases and the same timed check, but not from this script, which was written
afterwards. They were taken with `macro_cost_bench.py` in rounds of 5 samples, two rounds per revision. `tuples` and
`joined` alternated in one session; `fields` was measured in an earlier one, where `tuples` was within 1% of the values
shown. `joined` was measured as the working tree that became `20bce4b`.

Differences below about 1% are noise.

## Runtime

A runtime check never reads the form. It is written from the domain itself, so `mul(2) | mul(3)` is two tests:

```rust
return ((value % (2)) == 0) || ((value % (3)) == 0);
```

[`runtime.rs`](runtime.rs) compares this check, and a proven `Within` conversion, with handwritten code:

```sh
python3 xscript/asm_probe.py --levels=2,3 xscript/benchmarks/proof_forms/runtime.rs
```

Instructions, the same at `opt-level` 2 and 3:

| Target  | Check by hand | `try_make(..).is_ok()` | Return the number | `Within` conversion |
| ------- | ------------- | ---------------------- | ----------------- | ------------------- |
| x86-64  | 7             | 7                      | 2                 | 2                   |
| AArch64 | 10            | 8                      | 1                 | 1                   |
| ARMv7   | 12            | 12                     | 1                 | 1                   |
| i686    | 8             | 8                      | 2                 | 2                   |

The conversion compiles to the same code as returning the number. The check does so only on ARMv7; elsewhere the
instructions differ. These are counts, not timings.
