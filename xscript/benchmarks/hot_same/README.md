# Comparing a text with a fixed one

A text type with a list of values, `domain = {"draft", "published"}`, checks a value against each text of the list. In a
constant it cannot use `==`, which stable Rust does not allow there, so generated code calls
`typekin_proof::v1::internal::hot::same`. For a `&'static str` type the same code also runs at runtime, in `try_make`.

This benchmark asks how `same` should compare, and backs the comment in its body:

> No early exit, so LLVM can do loop unrolling and/or auto-vectorization.

## Variants

| Name         | How it compares                                                                        | In constants |
| ------------ | -------------------------------------------------------------------------------------- | ------------ |
| `early_exit` | Byte by byte, and leaves at the first difference. This was `same` before.              | Yes          |
| `same`       | Collects the differences of all bytes with a bitwise or, and looks at the result once. | Yes          |
| `bytes`      | `matches!(value.as_bytes(), b"draft" \| b"published")`                                 | Yes          |
| `eq`         | `value == "draft"`                                                                     | No           |

All check the length first. The fixed text is known when the check is compiled, so its length is too.

## The claim

In `early_exit`, each byte decides whether the next one is read at all. LLVM keeps that order, so it compares one byte
at a time. `bytes` has the same problem: rustc turns the pattern into one test per byte.

In `same`, no byte decides anything before the end. LLVM may read them in any order and size, and combines them. The
machine code that `--asm` prints shows how, at `opt-level = 3`:

- **Loop unrolling:** no loop is left in `same_16`, `same_45`, `same_256` or `short_same`.
- **Auto-vectorization:** `same_16` compares all 16 bytes with one SIMD instruction (`pcmpeqb`), `same_45` and
  `same_256` with several.
- **Wider reads:** in the list of short texts, `"draft"` is one comparison of 4 bytes and one of 1 byte, in ordinary
  registers.

`early_exit_16` stays a loop over single bytes.

At `opt-level = "s"`, neither happens: `same_16` is also a loop over single bytes. Its loop has one branch and that of
`early_exit_16` two; equal texts take it about 40% less time.

## Results

Measured on 2026-12-25, on an AMD Ryzen 9 9950X3D2 with `rustc 1.101.0` (LLVM 23.1.8), x86-64. Nanoseconds per check,
the best of 15 rounds.

Lists, checked with values that are in the list and values that are not:

| List                      | `opt-level` | `early_exit` | `same` | `bytes` | `eq` |
| ------------------------- | ----------- | ------------ | ------ | ------- | ---- |
| 5 texts of 1 to 13 bytes  | 3           | 1.5          | 1.5    | 1.4     | 1.4  |
| 5 texts of 1 to 13 bytes  | s           | 2.4          | 2.5    | 1.4     | 2.1  |
| 2 texts of about 45 bytes | 3           | 5.4          | 1.3    | 4.0     | 1.7  |
| 2 texts of about 45 bytes | s           | 17.2         | 10.5   | 3.5     | 1.9  |

Instructions of the same checks:

| List                      | `opt-level` | `early_exit` | `same` | `bytes` | `eq` |
| ------------------------- | ----------- | ------------ | ------ | ------- | ---- |
| 5 texts of 1 to 13 bytes  | 3           | 104          | 51     | 81      | 34   |
| 5 texts of 1 to 13 bytes  | s           | 117          | 73     | 82      | 31   |
| 2 texts of about 45 bytes | 3           | 107          | 75     | 190     | 18   |
| 2 texts of about 45 bytes | s           | 26           | 28     | 190     | 17   |

One text by length:

| Length    | `opt-level` | Equal: `early_exit` | `same` | `bytes` | First byte differs: `early_exit` | `same` | `bytes` |
| --------- | ----------- | ------------------- | ------ | ------- | -------------------------------- | ------ | ------- |
| 16 bytes  | 3           | 4.9                 | 1.2    | 1.9     | 1.4                              | 1.3    | 1.3     |
| 32 bytes  | 3           | 8.8                 | 1.2    | 3.3     | 1.4                              | 1.3    | 1.3     |
| 45 bytes  | 3           | 11.9                | 1.7    | 5.2     | 1.3                              | 1.7    | 1.3     |
| 64 bytes  | 3           | 16.6                | 1.5    | 6.1     | 0.9                              | 1.5    | 1.3     |
| 128 bytes | 3           | 31.5                | 2.0    | 11.7    | 1.1                              | 2.4    | 0.9     |
| 256 bytes | 3           | 69.1                | 3.5    | 23.1    | 1.1                              | 3.6    | 0.9     |
| 16 bytes  | s           | 8.5                 | 4.8    | 1.9     | 1.4                              | 4.8    | 1.2     |
| 32 bytes  | s           | 17.0                | 9.5    | 3.5     | 1.1                              | 9.5    | 1.1     |
| 45 bytes  | s           | 24.0                | 13.7   | 4.6     | 1.3                              | 13.7   | 1.1     |
| 64 bytes  | s           | 34.1                | 20.4   | 6.0     | 1.1                              | 20.4   | 1.2     |
| 128 bytes | s           | 71.3                | 44.8   | 12.0    | 0.7                              | 44.1   | 1.1     |
| 256 bytes | s           | 142.7               | 93.5   | 23.2    | 1.1                              | 93.7   | 1.1     |

For `same` and `bytes`, a difference in the last byte costs the same as equal texts, within 0.4 ns.

What they say:

- **`same` replaced `early_exit`** because long texts are 4 times faster at `opt-level = 3` and 1.6 times faster at `s`.
  Short ones take the same time, within the noise.
- **There is no length from which `bytes` is better.** At `opt-level = 3`, `same` wins at every length unless the first
  bytes differ; at `s`, `bytes` wins at every length. The macro cannot see the level, so it cannot choose.
- **At `s` there is room left.** Comparing 8 bytes at a time in `same` might close the gap. It has not been measured.

## Inlining

[`inline.py`](inline.py) asks whether `#[inline(always)]` on `same` is worth its code. It is: a call takes up to 3 times
as long for a list of texts, and saves little, as each text of the list needs a call of its own.

`inlined` is the function as it is. `called` calls a copy of it that all callers share. The instructions are those of
the calling function; those of code that calls share are in the last row. Best of 45 rounds, on the machine above.

### `opt-level = 3`

| Case                | ns, `inlined` | ns, `called` | instructions, `inlined` | instructions, `called` |
| ------------------- | ------------- | ------------ | ----------------------- | ---------------------- |
| 1 short text        | 0.9           | 1.2          | 10                      | 3                      |
| 5 short texts       | 1.4           | 4.2          | 51                      | 44                     |
| 2 long texts        | 1.5           | 3.3          | 75                      | 23                     |
| Shared by all cases |               |              | 0                       | 75                     |

### `opt-level = s`

| Case                | ns, `inlined` | ns, `called` | instructions, `inlined` | instructions, `called` |
| ------------------- | ------------- | ------------ | ----------------------- | ---------------------- |
| 1 short text        | 1.1           | 1.0          | 16                      | 3                      |
| 5 short texts       | 2.5           | 4.5          | 73                      | 44                     |
| 2 long texts        | 10.4          | 12.1         | 28                      | 23                     |
| Shared by all cases |               |              | 0                       | 15                     |

## Run it

```sh
python3 xscript/benchmarks/hot_same/bench.py

# The section on inlining.
python3 xscript/benchmarks/hot_same/inline.py

# The machine code behind the claim.
python3 xscript/benchmarks/hot_same/bench.py --levels 3 --asm same_16 same_45 same_256 short_same early_exit_16
```

The script builds [`bench.rs`](bench.rs) against the `typekin-proof` of this checkout with cargo, so `same` is always
the current one. Run it once at a time, as it reuses its build folder. `--toolchain` and `--levels` select the compiler
and the `opt-level`s.

Differences below about 0.3 ns are noise.
