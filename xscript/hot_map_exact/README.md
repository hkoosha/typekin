# `hot::map` in the exact integer types

`typekin_proof::internal::hot::map` converts the value of a `Rescale` friend. It takes every number as a `u128`, so one
function works for all types. This asks whether it would be faster in the exact types: the offset in the unsigned type
of the source, and the product in the smallest type that holds it.

## Findings

- **For single conversions, hardly.** The constants and the range of the source are known when it is compiled, so LLVM
  already leaves out most of the `u128`. Exact types save 0.1 to 0.5 ns per call. Where each conversion waits for the
  one before, the signed ones even take about 1 ns longer.
- **For slices of small numbers, yes.** At `opt-level = 3`, `u8` to `u16` is about 2.5 times faster and `i16` to `i8`
  about 4 times: with exact types LLVM converts several numbers at once with SIMD instructions. This needs a source with
  `unsafe_code = allow`; the check of `deny` prevents most of it. At `s`, `u8` to `u16` is 3 times slower instead.
- **`usize` to `u8` gains about 1.3 ns per call** at `opt-level = 3`, although its product still needs a `u128`. `u64`
  to `u64` needs one too, and gains nothing.
- **Const generics alone change little.** Passing the scales as `const` arguments gives LLVM nothing new, as `map` is
  always inlined with constants.
- **The range matters more than the types.** Without it, `u128` takes up to 2.4 times as long per call. Generated code
  always gives it, see below.

`map` stays as it is. A const generic cannot stand for a type, and stable constants cannot call trait methods, so exact
types would need a function per pair of types, or the calculation in the generated code.

## Variants

| Name             | The conversion                                                                      |
| ---------------- | ----------------------------------------------------------------------------------- |
| `u128`           | What the macro generates. For "unknown", `map` called with constants.               |
| const generics   | `map`, with the scales as const generics.                                           |
| exact            | The same calculation in the exact types, written by hand. The macro cannot do this. |

What LLVM knows about the range of the source:

- **`allow`:** the source has `unsafe_code = allow`, the default. Reading it tells LLVM the range.
- **`deny`:** the source has `unsafe_code = deny`. The conversion checks the range, and panics outside of it.
- **unknown:** the source is the primitive, and nothing says that it is in the range. Generated code does not do this:
  for a primitive friend, the scale is the whole type.

Conversions from or to a `u128` are left out, as there is no smaller type for them.

## Results

Measured on 2026-12-27, on an AMD Ryzen 9 9950X3D2 with `rustc 1.101.0`, x86-64. Nanoseconds, the best of 135 rounds.
`=` marks a function that LLVM removed, because another one has the same machine code.

### `opt-level = 3`

ns per call:

| Case            | `allow`: `u128` | `allow`: const generics | `allow`: exact | `deny`: `u128` | `deny`: exact | unknown: `u128` | unknown: exact |
| --------------- | --------------- | ----------------------- | -------------- | -------------- | ------------- | --------------- | -------------- |
| `u8` to `u16`   | 1.3             | 1.3                     | 1.1            | 1.3            | 1.2           | 3.1             | 1.1            |
| `i16` to `i8`   | 1.8             | 1.6                     | 1.5            | 2.1            | 1.6           | 4.0             | 1.5            |
| `i32` to `i32`  | 1.4             | 1.4                     | 1.3            | 1.6            | 1.4           | 3.0             | 1.3            |
| `u32` to `u16`  | 1.2             | 1.2                     | 1.1            | 1.2            | 1.1           | 1.2             | 1.1            |
| `u64` to `u8`   | 1.2             | 1.1                     | 1.1            | 1.2            | 1.1           | 1.8             | 1.1            |
| `u64` to `u64`  | 2.0             | 2.0                     | 2.0            | 2.1            | 2.0           | 2.0             | 2.0            |
| `usize` to `u8` | 3.4             | 2.8                     | 2.1            | 3.4            | 2.1           | 2.8             | 2.1            |

ns per call, each waiting for the one before:

| Case            | `allow`: `u128` | `allow`: const generics | `allow`: exact | `deny`: `u128` | `deny`: exact | unknown: `u128` | unknown: exact |
| --------------- | --------------- | ----------------------- | -------------- | -------------- | ------------- | --------------- | -------------- |
| `u8` to `u16`   | 5.9             | 5.9                     | 5.7            | 5.9            | 5.7           | 9.2             | 5.7            |
| `i16` to `i8`   | 5.6             | 5.1                     | 6.4            | 5.6            | 6.4           | 8.7             | 6.2            |
| `i32` to `i32`  | 5.6             | 5.6                     | 6.7            | 5.4            | 6.6           | 6.9             | 6.7            |
| `u32` to `u16`  | 5.9             | 6.0                     | 5.7            | 5.9            | 5.8           | 6.0             | 5.7            |
| `u64` to `u8`   | 6.2             | 6.0                     | 5.7            | 6.2            | 5.7           | 7.2             | 5.7            |
| `u64` to `u64`  | 7.1             | 7.1                     | 7.1            | 7.1            | 7.0           | 7.0             | 7.1            |
| `usize` to `u8` | 9.2             | 8.5                     | 7.3            | 9.2            | 7.3           | 8.5             | 7.3            |

ns per number of a slice:

| Case            | `allow`: `u128` | `allow`: const generics | `allow`: exact | `deny`: `u128` | `deny`: exact | unknown: `u128` | unknown: exact |
| --------------- | --------------- | ----------------------- | -------------- | -------------- | ------------- | --------------- | -------------- |
| `u8` to `u16`   | 0.8             | 0.8                     | 0.3            | 0.8            | 0.7           | 2.5             | 0.3            |
| `i16` to `i8`   | 1.3             | 1.5                     | 0.3            | 1.5            | 1.1           | 3.5             | 0.3            |
| `i32` to `i32`  | 1.1             | 1.1                     | 1.0            | 2.2            | 1.1           | 2.5             | 1.0            |
| `u32` to `u16`  | 0.9             | 0.9                     | 0.7            | 0.9            | 0.7           | 0.9             | 0.7            |
| `u64` to `u8`   | 0.8             | 0.7                     | 0.7            | 0.8            | 0.6           | 1.4             | 0.6            |
| `u64` to `u64`  | 1.8             | 1.8                     | 1.8            | 1.7            | 1.7           | 1.8             | 1.8            |
| `usize` to `u8` | 2.7             | 2.3                     | 1.9            | 2.7            | 1.9           | 2.3             | 1.9            |

Instructions per call:

| Case            | `allow`: `u128` | `allow`: const generics | `allow`: exact | `deny`: `u128` | `deny`: exact | unknown: `u128` | unknown: exact |
| --------------- | --------------- | ----------------------- | -------------- | -------------- | ------------- | --------------- | -------------- |
| `u8` to `u16`   | 16              | 16                      | 12             | 23             | 16            | 49              | 12             |
| `i16` to `i8`   | 31              | 28                      | 20             | 44             | 26            | 73              | 20             |
| `i32` to `i32`  | 31              | 31                      | 22             | 44             | 28            | 68              | 22             |
| `u32` to `u16`  | 20              | 20                      | 15             | 27             | 19            | 20              | 15             |
| `u64` to `u8`   | 19              | 17                      | 14             | 26             | 18            | 36              | 14             |
| `u64` to `u64`  | 39              | 39                      | 39             | 47             | 44            | 39              | 39             |
| `usize` to `u8` | =               | 55                      | =              | 62             | 41            | 55              | 41             |

### `opt-level = s`

ns per call:

| Case            | `allow`: `u128` | `allow`: const generics | `allow`: exact | `deny`: `u128` | `deny`: exact | unknown: `u128` | unknown: exact |
| --------------- | --------------- | ----------------------- | -------------- | -------------- | ------------- | --------------- | -------------- |
| `u8` to `u16`   | 4.5             | 4.5                     | 4.3            | 4.5            | 4.3           | 6.1             | 4.3            |
| `i16` to `i8`   | 1.7             | 1.5                     | 1.4            | 1.9            | 1.5           | 3.3             | 1.4            |
| `i32` to `i32`  | 1.3             | 1.2                     | 1.2            | 1.5            | 1.2           | 2.9             | 1.1            |
| `u32` to `u16`  | 1.1             | 1.0                     | 0.8            | 1.1            | 0.9           | 1.0             | 0.9            |
| `u64` to `u8`   | 1.0             | 0.9                     | 0.8            | 1.1            | 0.9           | 2.2             | 0.9            |
| `u64` to `u64`  | 2.1             | 2.1                     | 2.1            | 2.2            | 2.2           | 2.1             | 2.1            |
| `usize` to `u8` | 2.9             | 1.9                     | 1.8            | 2.9            | 1.7           | 1.9             | 1.8            |

ns per call, each waiting for the one before:

| Case            | `allow`: `u128` | `allow`: const generics | `allow`: exact | `deny`: `u128` | `deny`: exact | unknown: `u128` | unknown: exact |
| --------------- | --------------- | ----------------------- | -------------- | -------------- | ------------- | --------------- | -------------- |
| `u8` to `u16`   | 6.1             | 6.1                     | 6.0            | 6.1            | 6.0           | 7.8             | 5.9            |
| `i16` to `i8`   | 5.5             | 5.1                     | 6.4            | 5.1            | 6.4           | 6.7             | 6.3            |
| `i32` to `i32`  | 5.5             | 5.5                     | 6.6            | 4.6            | 6.6           | 6.8             | 6.6            |
| `u32` to `u16`  | 5.9             | 5.9                     | 5.7            | 5.9            | 5.7           | 5.9             | 5.7            |
| `u64` to `u8`   | 6.2             | 5.9                     | 5.7            | 6.2            | 5.7           | 7.5             | 5.7            |
| `u64` to `u64`  | 8.0             | 8.0                     | 8.0            | 8.1            | 8.0           | 8.0             | 8.0            |
| `usize` to `u8` | 8.9             | 8.2                     | 7.7            | 8.9            | 7.7           | 8.2             | 7.7            |

ns per number of a slice:

| Case            | `allow`: `u128` | `allow`: const generics | `allow`: exact | `deny`: `u128` | `deny`: exact | unknown: `u128` | unknown: exact |
| --------------- | --------------- | ----------------------- | -------------- | -------------- | ------------- | --------------- | -------------- |
| `u8` to `u16`   | 0.8             | 0.8                     | 2.5            | 0.8            | 2.5           | 1.5             | 2.5            |
| `i16` to `i8`   | 1.3             | 1.2                     | 1.0            | 1.5            | 1.1           | 2.0             | 1.0            |
| `i32` to `i32`  | 1.2             | 1.1                     | 1.1            | 1.4            | 1.1           | 2.1             | 1.1            |
| `u32` to `u16`  | 0.9             | 0.9                     | 0.7            | 0.9            | 0.7           | 0.9             | 0.7            |
| `u64` to `u8`   | 0.8             | 0.7                     | 0.6            | 0.8            | 0.6           | 1.8             | 0.6            |
| `u64` to `u64`  | 1.8             | 1.8                     | 1.8            | 1.8            | 1.8           | 1.8             | 1.8            |
| `usize` to `u8` | 2.1             | 1.6                     | 1.4            | 2.1            | 1.4           | 1.6             | 1.4            |

Instructions per call:

| Case            | `allow`: `u128` | `allow`: const generics | `allow`: exact | `deny`: `u128` | `deny`: exact | unknown: `u128` | unknown: exact |
| --------------- | --------------- | ----------------------- | -------------- | -------------- | ------------- | --------------- | -------------- |
| `u8` to `u16`   | 16              | 16                      | 12             | 23             | 16            | 38              | 12             |
| `i16` to `i8`   | 31              | 27                      | 21             | 43             | 26            | 56              | 20             |
| `i32` to `i32`  | 30              | 30                      | 22             | 42             | 28            | 57              | 22             |
| `u32` to `u16`  | 20              | 20                      | 16             | 27             | 20            | 20              | 16             |
| `u64` to `u8`   | 19              | 17                      | 14             | 26             | 18            | 35              | 14             |
| `u64` to `u64`  | 33              | 33                      | 33             | 39             | 37            | 33              | 33             |
| `usize` to `u8` | =               | 37                      | =              | 46             | 30            | 37              | 30             |

## Run it

```sh
python3 xscript/hot_map_exact/bench.py
```

[`bench.py`](bench.py) builds [`bench.rs`](bench.rs) against the typekin of this checkout with cargo's release profile.
Before it measures, the program checks that all variants give the same results. Run it once at a time, as it reuses its
build folder. `--toolchain` and `--levels` select the compiler and the `opt-level`s.

Differences below about 0.2 ns are noise.
