# Inlining `hot::rescale`

`typekin_proof::v1::internal::hot::rescale` converts the value of a `Rescale` friend. Generated code calls it with constants
for everything but the value. This asks whether `#[inline(always)]` on it is worth its code.

**All numbers here are for the code of 2026-12-25.** The function was called `map` then, and calculated in `u128` with
a remainder. For spans of up to 64 bits, the inlined function now usually takes fewer instructions and less time, see
[`hot_map_exact`](../hot_map_exact/README.md). A call has not been measured again. The calculation for longer spans is
almost the same as then.

## Findings

- **It is, in a tight loop.** At `opt-level = 3`, a call takes up to 4 times as long.
  [A larger program](#in-a-larger-program) can be faster with shared `u128` conversions.
- **The constants make the difference.** In a shared copy, the spans are ordinary arguments, so it has to divide.
  Inlined, the divisions become multiplications.
- **At `s`, it gains less.** The conversions with a `u128` take 77 to 144 instructions each, but still less time than a
  call.

## Why `muldiv_wide` is always inlined

`muldiv_wide`, the part of `rescale` for spans of 2^64 and more, first had a plain `#[inline]`, so that LLVM could share
it where size matters. We changed that to `#[inline(always)]` on 2026-12-25, because the hint gave the right result only
by luck.

A one-off experiment showed it. Merging its helper `divide` into it, which changes nothing in what it computes, made
LLVM stop inlining it into two of the three conversions with a `u128`, at `opt-level = 3`:

| Conversion         | ns, hint | ns, hint, merged | ns, `always`, merged |
| ------------------ | -------- | ---------------- | -------------------- |
| `u8` to `u128`     | 6.3      | 11.3             | 6.4                  |
| `u128` to `u128`   | 7.0      | 12.5             | 6.9                  |
| `u128` to `u8`     | 3.7      | 3.7              | 3.7                  |

LLVM weighs the size of a function against a limit, and `muldiv_wide` is probably close to it. A small edit or a new
LLVM could cost half the speed. The assembly tests would probably miss it: both sides they compare call `rescale`.

The price is size at `s`. There, each conversion onto a `u128` had 31 to 33 instructions and shared 228. Now each has
133 to 144, but takes about 4 ns less. Conversions up to 64 bits do not change: the constants select their path while
compiling. We accept it, since `u128` conversions are rare, and `hot` is there for speed.

The scripts here cannot repeat the experiment, as they measure the code as it is.

## Results

Measured on 2026-12-25, on an AMD Ryzen 9 9950X3D2 with `rustc 1.101.0`, x86-64. Nanoseconds per call, the best of 45
rounds.

`inlined` is the function as it is. `called` calls a copy of it that all callers share. The instructions are those of
the calling function; those of code that calls share are in the last row.

### `opt-level = 3`

| Case                | ns, `inlined` | ns, `called` | instructions, `inlined` | instructions, `called` |
| ------------------- | ------------- | ------------ | ----------------------- | ---------------------- |
| `u8` to `u16`       | 3.2           | 5.2          | 49                      | 15                     |
| `i16` to `i8`       | 4.1           | 4.7          | 73                      | 18                     |
| `u64` to `u64`      | 1.1           | 4.7          | 16                      | 14                     |
| `u8` to `u128`      | 6.5           | 15.8         | 165                     | 16                     |
| `u128` to `u8`      | 3.8           | 14.9         | 85                      | 13                     |
| `u128` to `u128`    | 7.2           | 12.5         | 162                     | 16                     |
| Shared by all cases |               |              | 0                       | 284                    |

### `opt-level = s`

| Case                | ns, `inlined` | ns, `called` | instructions, `inlined` | instructions, `called` |
| ------------------- | ------------- | ------------ | ----------------------- | ---------------------- |
| `u8` to `u16`       | 6.2           | 6.3          | 38                      | 15                     |
| `i16` to `i8`       | 3.2           | 4.7          | 56                      | 18                     |
| `u64` to `u64`      | 2.0           | 4.8          | 17                      | 14                     |
| `u8` to `u128`      | 12.7          | 17.9         | 133                     | 16                     |
| `u128` to `u8`      | 3.8           | 14.4         | 77                      | 13                     |
| `u128` to `u128`    | 8.1           | 12.2         | 144                     | 16                     |
| Shared by all cases |               |              | 0                       | 285                    |

## In a larger program

The callers above run in a tight loop, with everything in the CPU cache. [`program.py`](program.py) measures the macro's
own output in a program with 20 `Rescale` pairs, each converted in 1, 10 or 100 functions that run in random order.
`called` wraps the conversion of each pair in one function that is never inlined: that copy still has the constants of
its pair.

- **Inlining is a trade.** With one use of each `u128` pair it saves about 1 ns at `opt-level = 3`. With 10 uses and
  more it is 20 to 35% slower there and takes 5 to 11 times the code. Up to 64 bits, the times stay within 1 ns.
- **`always` stays.** Few programs convert to or from a `u128` in that many places. One that does can wrap the
  conversion in an `#[inline(never)]` function of its own, as `called` does.

The times are per call of such a function in random order; "none" is the same program without the conversions. KiB is
the machine code that the conversions add. Built with cargo's release profile and `rustc 1.101.0`; two runs agree within
1 ns.

### `opt-level = 3`

| Conversions   | Uses of each | ns, none | ns, `inlined` | ns, `called` | KiB, `inlined` | KiB, `called` |
| ------------- | ------------ | -------- | ------------- | ------------ | -------------- | ------------- |
| up to 64 bits | 1            | 6.8      | 7.2           | 7.6          | 1.1            | 1.4           |
| up to 64 bits | 10           | 7.1      | 7.6           | 7.9          | 10.8           | 3.8           |
| up to 64 bits | 100          | 7.9      | 10.4          | 9.8          | 100.9          | 20.7          |
| u128          | 1            | 6.7      | 9.0           | 9.9          | 5.4            | 6.3           |
| u128          | 10           | 7.2      | 12.5          | 9.5          | 54.1           | 10.4          |
| u128          | 100          | 8.4      | 15.6          | 12.9         | 541.1          | 49.5          |

### `opt-level = s`

| Conversions   | Uses of each | ns, none | ns, `inlined` | ns, `called` | KiB, `inlined` | KiB, `called` |
| ------------- | ------------ | -------- | ------------- | ------------ | -------------- | ------------- |
| up to 64 bits | 1            | 6.8      | 7.5           | 7.8          | 1.0            | 1.2           |
| up to 64 bits | 10           | 6.9      | 7.8           | 8.3          | 9.5            | 2.0           |
| up to 64 bits | 100          | 7.5      | 10.9          | 9.8          | 95.6           | 11.2          |
| u128          | 1            | 7.1      | 11.5          | 12.4         | 4.6            | 5.3           |
| u128          | 10           | 6.9      | 14.2          | 11.8         | 45.6           | 8.5           |
| u128          | 100          | 8.4      | 17.1          | 14.3         | 456.1          | 40.7          |

## Run it

```sh
python3 xscript/benchmarks/hot_map/inline.py

# In a larger program: about half a minute.
python3 xscript/benchmarks/hot_map/program.py
```

[`inline.py`](inline.py) builds this checkout's `typekin-proof` as it is, and against it the callers in
[`inline.rs`](inline.rs), once with a wrapper around the function that is never inlined. `--toolchain` and `--levels`
select the compiler and the `opt-level`s.

Differences below about 0.6 ns are noise.
