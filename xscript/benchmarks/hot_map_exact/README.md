# `hot::rescale` in the exact integer types

`typekin_proof::v1::internal::hot::rescale` converts the value of a `Rescale` friend. It takes every number as a `u128`, so
one function works for all types. It used to calculate in `u128` too, and to round by comparing the remainder. Now:

- It calculates in the exact types: the offset in the smallest type that holds the span of the source, and the rest in
  the smallest of `u32`, `u64` and `u128` that is large enough.
- It rounds without a remainder: it adds half the divisor before it divides.

This asks what that is worth.

## Findings

- **Slices gain the most.** At `opt-level = 3`, `i16` to `i8` takes 0.2 instead of 1.5 ns per number, and `u8` to
  `u16` 0.1 instead of 0.8. All others are faster too, also in safe code.
- **Single conversions take 0.2 to 0.5 ns less** at `opt-level = 3` with `unsafe`, and `usize` to `u8` 1.4 ns less. Most
  need half the instructions or fewer.
- **Conversions that wait for the one before gain 1.0 to 3.1 ns** at `opt-level = 3`, except for signed ones. Those take
  about as long as before, from 0.3 ns less to 0.3 ns more.
- **At `s`, two things are slower.** Slices of `u8` to `u16` take 1.9 instead of 0.8 ns per number. Signed conversions
  in safe code that wait for the one before take 5.1 to 5.2 instead of 4.4 ns.
- **The range of the source hardly matters any more.** Without it, the calculation in `u128` took up to 2.5 times as
  long per call. In the exact types it takes the same time at `opt-level = 3`.

## Why no remainder

To round to the nearest number, `rescale` first divided, and then compared the remainder with what was missing to the
next number. Exact types alone, still with the remainder, made slices faster, but signed conversions that wait for the
one before slower: 6.6 instead of 5.0 ns for `i16` to `i8`, and 6.8 instead of 5.5 ns for `i32` to `i32`.

`(product + divisor / 2) / divisor` gives the same number with a single division. Below zero, a half must be rounded
down. For an even divisor, 1 less is added there; an odd one has no halves. That is one comparison, only for signed
targets.

A branch that the processor can predict would not help: whether to round up is random for most inputs.

Spans of more than 64 bits still use the remainder, because the sum could overflow.

## Why one function

`rescale` selects the types by the two scales. They are constants, so only one way is left in the program.

- **Const generics** can't select them. The scale of a generic friend, such as `Rescale for Celsius<T>`, depends on `T`,
  and stable Rust does not allow that in a const generic argument.
- **A function per type** can't be called for a typekin friend: the macro sees its name, but not the type it holds. A
  trait could select the function, but stable Rust can't call trait methods in constants.

The check in safe code is `hot::holds`. It compares the value with both ends of the scale, instead of subtracting first.
LLVM turns that into a comparison in the type of the source by itself.

## Variants

| Name   | The conversion                                                                |
| ------ | ----------------------------------------------------------------------------- |
| `u128` | How `rescale` calculated before. [`bench.rs`](bench.rs) keeps a copy.         |
| exact  | What the macro generates now. For "unknown", `rescale` called with constants. |

What LLVM knows about the range of the source:

- **`unsafe`:** built with `TYPEKIN_TEST_FLAGS=unsafe__always_required`. Reading the source tells LLVM the range.
- **safe:** built without `unsafe`, the default. The conversion checks the range, and panics outside of it.
- **unknown:** the source is the primitive, and nothing says that it is in the range. Generated code does not do this:
  for a primitive friend, the scale is the whole type.

All types use the `plain_storage` overlay. With `unsafe`, small ones would otherwise be stored as an enum, and the macro
would limit the result once more, which the `u128` variants don't do.

Conversions from or to a `u128` are left out, as there is no smaller type for them.

## Results

Measured on 2026-12-27, on an AMD Ryzen 9 9950X3D2 with `rustc 1.101.0`, x86-64. Nanoseconds, the best of 135 rounds.
`=` marks a function that LLVM removed, because another one has the same machine code. In the build these numbers are
from, only the source used `unsafe`, and the target was always safe. `bench.py` uses it for both in the `unsafe` columns.

### `opt-level = 3`

ns per call:

| Case            | `unsafe`: `u128` | `unsafe`: exact | safe: `u128` | safe: exact | unknown: `u128` | unknown: exact |
| --------------- | ---------------- | --------------- | ------------ | ----------- | --------------- | -------------- |
| `u8` to `u16`   | 1.3              | 0.9             | 1.3          | 0.9         | 3.1             | 0.9            |
| `i16` to `i8`   | 1.6              | 1.1             | 1.9          | 1.1         | 4.0             | 1.1            |
| `i32` to `i32`  | 1.4              | 1.1             | 1.6          | 1.1         | 3.0             | 1.1            |
| `u32` to `u16`  | 1.2              | 0.9             | 1.2          | 1.1         | 1.2             | 0.9            |
| `u64` to `u8`   | 1.1              | 0.9             | 1.2          | 1.1         | 1.8             | 0.9            |
| `u64` to `u64`  | 2.0              | 1.8             | 2.1          | 1.8         | 2.0             | 1.8            |
| `usize` to `u8` | 2.8              | 1.4             | 2.8          | 1.4         | 2.8             | 1.4            |

ns per call, each waiting for the one before:

| Case            | `unsafe`: `u128` | `unsafe`: exact | safe: `u128` | safe: exact | unknown: `u128` | unknown: exact |
| --------------- | ---------------- | --------------- | ------------ | ----------- | --------------- | -------------- |
| `u8` to `u16`   | 5.9              | 4.6             | 5.9          | 4.7         | 9.1             | 4.6            |
| `i16` to `i8`   | 5.0              | 5.3             | 5.0          | 5.1         | 8.7             | 5.3            |
| `i32` to `i32`  | 5.5              | 5.2             | 5.4          | 5.2         | 6.7             | 5.2            |
| `u32` to `u16`  | 6.0              | 4.6             | 5.9          | 4.7         | 6.0             | 4.6            |
| `u64` to `u8`   | 6.0              | 4.7             | 5.9          | 4.6         | 7.2             | 4.6            |
| `u64` to `u64`  | 7.0              | 6.0             | 7.0          | 6.0         | 7.0             | 6.0            |
| `usize` to `u8` | 8.5              | 5.4             | 8.5          | 5.4         | 8.5             | 5.4            |

ns per number of a slice:

| Case            | `unsafe`: `u128` | `unsafe`: exact | safe: `u128` | safe: exact | unknown: `u128` | unknown: exact |
| --------------- | ---------------- | --------------- | ------------ | ----------- | --------------- | -------------- |
| `u8` to `u16`   | 0.8              | 0.1             | 0.8          | 0.5         | 2.5             | 0.1            |
| `i16` to `i8`   | 1.5              | 0.2             | 1.4          | 0.6         | 3.5             | 0.2            |
| `i32` to `i32`  | 1.2              | 0.5             | 1.3          | 0.6         | 2.6             | 0.5            |
| `u32` to `u16`  | 0.9              | 0.3             | 0.9          | 0.4         | 0.9             | 0.4            |
| `u64` to `u8`   | 0.7              | 0.3             | 0.8          | 0.4         | 1.4             | 0.3            |
| `u64` to `u64`  | 1.8              | 1.3             | 1.7          | 1.3         | 1.8             | 1.3            |
| `usize` to `u8` | 2.3              | 1.0             | 2.3          | 1.0         | 2.3             | 1.0            |

Instructions per call:

| Case            | `unsafe`: `u128` | `unsafe`: exact | safe: `u128` | safe: exact | unknown: `u128` | unknown: exact |
| --------------- | ---------------- | --------------- | ------------ | ----------- | --------------- | -------------- |
| `u8` to `u16`   | 16               | 7               | 20           | 14          | 49              | 7              |
| `i16` to `i8`   | 28               | 11              | 38           | 18          | 74              | 11             |
| `i32` to `i32`  | 30               | 10              | 40           | 18          | 68              | 10             |
| `u32` to `u16`  | 20               | 8               | 24           | 15          | 20              | 8              |
| `u64` to `u8`   | 17               | 8               | 21           | 16          | 36              | 8              |
| `u64` to `u64`  | 39               | 31              | 44           | 39          | 39              | 31             |
| `usize` to `u8` | =                | =               | 55           | 29          | 55              | 29             |

### `opt-level = s`

ns per call:

| Case            | `unsafe`: `u128` | `unsafe`: exact | safe: `u128` | safe: exact | unknown: `u128` | unknown: exact |
| --------------- | ---------------- | --------------- | ------------ | ----------- | --------------- | -------------- |
| `u8` to `u16`   | 4.4              | 3.2             | 4.4          | 3.2         | 6.1             | 3.2            |
| `i16` to `i8`   | 1.5              | 1.1             | 1.7          | 1.0         | 3.3             | 1.0            |
| `i32` to `i32`  | 1.2              | 0.7             | 1.4          | 0.9         | 2.9             | 1.1            |
| `u32` to `u16`  | 0.9              | 1.0             | 1.0          | 0.7         | 1.0             | 1.1            |
| `u64` to `u8`   | 0.9              | 0.7             | 0.9          | 1.1         | 2.2             | 0.7            |
| `u64` to `u64`  | 2.1              | 1.7             | 2.2          | 1.7         | 2.1             | 1.7            |
| `usize` to `u8` | 1.9              | 1.6             | 1.9          | 1.6         | 1.9             | 1.6            |

ns per call, each waiting for the one before:

| Case            | `unsafe`: `u128` | `unsafe`: exact | safe: `u128` | safe: exact | unknown: `u128` | unknown: exact |
| --------------- | ---------------- | --------------- | ------------ | ----------- | --------------- | -------------- |
| `u8` to `u16`   | 6.0              | 4.8             | 6.0          | 4.8         | 7.7             | 4.8            |
| `i16` to `i8`   | 5.0              | 5.2             | 4.4          | 5.1         | 6.5             | 5.2            |
| `i32` to `i32`  | 5.3              | 5.2             | 4.4          | 5.2         | 6.6             | 5.2            |
| `u32` to `u16`  | 5.8              | 4.6             | 5.8          | 4.6         | 5.9             | 4.6            |
| `u64` to `u8`   | 5.8              | 4.6             | 5.9          | 4.6         | 7.5             | 4.6            |
| `u64` to `u64`  | 7.9              | 6.8             | 7.9          | 6.8         | 7.9             | 6.8            |
| `usize` to `u8` | 8.2              | 6.3             | 8.2          | 6.4         | 8.2             | 6.4            |

ns per number of a slice:

| Case            | `unsafe`: `u128` | `unsafe`: exact | safe: `u128` | safe: exact | unknown: `u128` | unknown: exact |
| --------------- | ---------------- | --------------- | ------------ | ----------- | --------------- | -------------- |
| `u8` to `u16`   | 0.8              | 1.9             | 0.8          | 1.9         | 1.5             | 1.9            |
| `i16` to `i8`   | 1.1              | 0.6             | 1.3          | 0.6         | 1.9             | 0.6            |
| `i32` to `i32`  | 1.1              | 0.5             | 1.4          | 0.6         | 2.0             | 0.5            |
| `u32` to `u16`  | 0.9              | 0.4             | 0.9          | 0.4         | 0.9             | 0.4            |
| `u64` to `u8`   | 0.7              | 0.4             | 0.8          | 0.4         | 1.8             | 0.4            |
| `u64` to `u64`  | 1.7              | 1.8             | 1.8          | 1.8         | 1.7             | 1.7            |
| `usize` to `u8` | 1.6              | 1.2             | 1.6          | 1.2         | 1.8             | 1.2            |

Instructions per call:

| Case            | `unsafe`: `u128` | `unsafe`: exact | safe: `u128` | safe: exact | unknown: `u128` | unknown: exact |
| --------------- | ---------------- | --------------- | ------------ | ----------- | --------------- | -------------- |
| `u8` to `u16`   | 16               | 7               | 20           | 14          | 38              | 7              |
| `i16` to `i8`   | 28               | 13              | 36           | 18          | 56              | 13             |
| `i32` to `i32`  | 30               | 10              | 38           | 18          | 57              | 10             |
| `u32` to `u16`  | 20               | 8               | 24           | 15          | 20              | 8              |
| `u64` to `u8`   | 17               | 8               | 22           | 16          | 35              | 8              |
| `u64` to `u64`  | 33               | 14              | 37           | 21          | 33              | 14             |
| `usize` to `u8` | =                | =               | 37           | 13          | 37              | 13             |

## Run it

```sh
python3 xscript/benchmarks/hot_map_exact/bench.py
```

[`bench.py`](bench.py) builds [`bench.rs`](bench.rs) against the typekin of this checkout with cargo's release profile.
Before it measures, the program checks that all variants give the same results. Run it once at a time, as it reuses its
build folder. `--toolchain` and `--levels` select the compiler and the `opt-level`s.

Differences below about 0.2 ns are noise, and a single number can be off by more: at `s`, `u32` to `u16` takes 1.0 ns
with `unsafe` and 0.7 ns in safe code, although that needs more instructions.
