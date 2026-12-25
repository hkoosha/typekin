# Comparing a text with a fixed one

A text type with a list of values, `domain = {"draft", "published"}`, checks a value against each text of the list. In a
constant it cannot use `==`, which stable Rust does not allow there, so generated code calls
`typekin_proof::internal::text_within::same`. For a `&'static str` type the same code also runs at runtime, in `try_make`.

This benchmark asks how `same` should compare, and backs the comment in its body:

> Without an early exit, LLVM can optimize to compare many bytes at once.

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
machine code for five short texts shrinks from 104 to 51 instructions, and the time hardly grows with the length.

This holds at `opt-level = 3`. At `"s"`, `same` takes time in proportion to the length, so LLVM does not seem to combine
the bytes there.

The evidence so far is the number of instructions and the times below. `--asm` prints the machine code to check it
directly.

## Results

Measured on 2026-12-25, on an AMD Ryzen 9 9950X3D2 with `rustc 1.101.0` (LLVM 23.1.8), x86-64. Nanoseconds per check,
the best of 7 rounds.

Lists, checked with values that are in the list and values that are not:

| List                          | `opt-level` | `early_exit` | `same` | `bytes` | `eq` |
| ----------------------------- | ----------- | ------------ | ------ | ------- | ---- |
| 5 texts of 1 to 13 bytes      | 3           | 1.5          | 1.7    | 1.5     | 1.8  |
| 5 texts of 1 to 13 bytes      | s           | 2.5          | 2.9    | 1.5     | 2.8  |
| 2 texts of about 45 bytes     | 3           | 5.6          | 1.4    | 3.9     | 2.2  |
| 2 texts of about 45 bytes     | s           | 18.0         | 10.5   | 3.6     | 2.3  |

Instructions of the same checks:

| List                          | `opt-level` | `early_exit` | `same` | `bytes` | `eq` |
| ----------------------------- | ----------- | ------------ | ------ | ------- | ---- |
| 5 texts of 1 to 13 bytes      | 3           | 104          | 51     | 81      | 34   |
| 5 texts of 1 to 13 bytes      | s           | 117          | 73     | 82      | 31   |
| 2 texts of about 45 bytes     | 3           | 107          | 75     | 190     | 18   |
| 2 texts of about 45 bytes     | s           | 26           | 28     | 190     | 17   |

One text by length, `same` against `bytes`:

| Length    | `opt-level` | Equal: `same` | `bytes` | First byte differs: `same` | `bytes` |
| --------- | ----------- | ------------- | ------- | -------------------------- | ------- |
| 16 bytes  | 3           | 1.1           | 2.3     | 1.4                        | 1.4     |
| 32 bytes  | 3           | 1.4           | 4.5     | 1.2                        | 1.2     |
| 45 bytes  | 3           | 1.4           | 4.6     | 1.2                        | 1.1     |
| 64 bytes  | 3           | 1.2           | 6.2     | 1.2                        | 1.1     |
| 128 bytes | 3           | 1.7           | 11.5    | 1.7                        | 1.1     |
| 256 bytes | 3           | 2.8           | 22.9    | 2.8                        | 1.1     |
| 16 bytes  | s           | 3.8           | 1.8     | 3.8                        | 1.1     |
| 32 bytes  | s           | 8.0           | 3.5     | 8.0                        | 1.1     |
| 45 bytes  | s           | 11.9          | 4.4     | 11.9                       | 1.1     |
| 64 bytes  | s           | 18.3          | 6.4     | 18.3                       | 0.7     |
| 128 bytes | s           | 41.2          | 11.5    | 41.2                       | 1.1     |
| 256 bytes | s           | 91.2          | 22.9    | 91.5                       | 1.1     |

A difference in the last byte costs the same as equal texts, within 0.3 ns.

What they say:

- **`same` replaced `early_exit`** because long texts are 4 times faster at `opt-level = 3` and 1.7 times faster at `s`.
  Short ones take 0.2 to 0.4 ns more.
- **There is no length from which `bytes` is better.** At `opt-level = 3`, `same` wins at every length unless the first
  bytes differ; at `s`, `bytes` wins at every length. The macro cannot see the level, so it cannot choose.
- **At `s` there is room left.** Comparing 8 bytes at a time in `same` might close the gap. It has not been measured.

## Run it

```sh
python3 xscript/benchmarks/text_same/bench.py

# The machine code behind the claim.
python3 xscript/benchmarks/text_same/bench.py --levels 3 --asm same_16 early_exit_16
```

The script builds `typekin-proof` of this checkout and [`bench.rs`](bench.rs) with plain `rustc`, so `same` is always
the current one. `--toolchain` and `--levels` select the compiler and the `opt-level`s.

The numbers above come from the same variants and texts, but not from this script, which was written afterwards and has
only been type-checked, never run. In the table by length, the bytes of the texts differ from those of `bench.rs`.

Differences below about 0.3 ns are noise.
