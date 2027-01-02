# Inlining `hot::rescale`

`typekin_proof::v1::internal::hot::rescale` converts the value of a `Rescale` friend. Generated code calls it with
constants for everything but the value. This asks whether `#[inline(always)]` on it is worth its code.
[`hot_map_exact`](../hot_map_exact/README.md) is about how it calculates.

## Findings

- **It is, in a tight loop.** At `opt-level = 3`, a call takes 2 to 4 times as long.
  [A larger program](#in-a-larger-program) can be faster with shared `u128` conversions.
- **The constants make the difference.** In a shared copy, the spans are ordinary arguments, so it has to divide.
  Inlined, the divisions become multiplications.
- **Up to 64 bits, the inlined code is even shorter than a call.** The whole conversion takes 7 to 13 instructions, a
  call of the shared copy 14 to 18.
- **At `s`, it mostly gains less.** A call takes 1.4 to 3.7 times as long. The conversions with a `u128` take 77 to 144
  instructions each, but still less time than a call.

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
124 to 144, but takes about 4 ns less. Conversions up to 64 bits do not change: the constants select their path while
compiling. We accept it, since `u128` conversions are rare, and `hot` is there for speed.

The scripts here cannot repeat the experiment, as they measure the code as it is.

## Results

Measured on 2027-01-02, on an AMD Ryzen 9 9950X3D2 with `rustc 1.101.0`, x86-64. Nanoseconds per call, the best of 45
rounds.

`inlined` is the function as it is. `called` calls a copy of it that all callers share. The instructions are those of
the calling function; those of code that calls share are in the last row.

### `opt-level = 3`

| Case                | ns, `inlined` | ns, `called` | instructions, `inlined` | instructions, `called` |
| ------------------- | ------------- | ------------ | ----------------------- | ---------------------- |
| `u8` to `u16`       | 0.9           | 3.4          | 7                       | 15                     |
| `i16` to `i8`       | 1.3           | 3.9          | 11                      | 18                     |
| `u64` to `u64`      | 1.1           | 4.3          | 12                      | 14                     |
| `u8` to `u128`      | 5.8           | 12.8         | 154                     | 16                     |
| `u128` to `u8`      | 3.6           | 11.8         | 85                      | 13                     |
| `u128` to `u128`    | 6.9           | 17.8         | 162                     | 16                     |
| Shared by all cases |               |              | 0                       | 377                    |

### `opt-level = s`

| Case                | ns, `inlined` | ns, `called` | instructions, `inlined` | instructions, `called` |
| ------------------- | ------------- | ------------ | ----------------------- | ---------------------- |
| `u8` to `u16`       | 3.2           | 5.0          | 7                       | 15                     |
| `i16` to `i8`       | 1.0           | 3.7          | 13                      | 18                     |
| `u64` to `u64`      | 1.8           | 4.5          | 13                      | 14                     |
| `u8` to `u128`      | 12.1          | 17.4         | 124                     | 16                     |
| `u128` to `u8`      | 3.7           | 11.7         | 77                      | 13                     |
| `u128` to `u128`    | 7.9           | 17.5         | 144                     | 16                     |
| Shared by all cases |               |              | 0                       | 375                    |

## In a larger program

The callers above run in a tight loop, with everything in the CPU cache. [`program.py`](program.py) measures the macro's
own output in a program with 20 `Rescale` pairs, each converted in 1, 10 or 100 functions that run in random order.
`called` wraps the conversion of each pair in one function that is never inlined: that copy still has the constants of
its pair.

- **Inlining is a trade.** With one use of each `u128` pair it saves about 1 ns at `opt-level = 3`. With 10 uses and
  more it is 20 to 30% slower there and takes 5 to 11 times the code. Up to 64 bits, it saves up to about 1 ns with 1 or
  10 uses, and costs at most 0.5 ns with 100.
- **`always` stays.** Few programs convert to or from a `u128` in that many places. One that does can wrap the
  conversion in an `#[inline(never)]` function of its own, as `called` does.

The times are per call of such a function in random order; "none" is the same program without the conversions. KiB is
the machine code that the conversions add. Built with cargo's release profile and `rustc 1.101.0`. Two runs agree within
0.3 ns, except for 100 uses of each `u128` pair at `s`: there, `inlined` took 18.3 and 16.7 ns.

### `opt-level = 3`

| Conversions   | Uses of each | ns, none | ns, `inlined` | ns, `called` | KiB, `inlined` | KiB, `called` |
| ------------- | ------------ | -------- | ------------- | ------------ | -------------- | ------------- |
| up to 64 bits | 1            | 6.7      | 7.1           | 7.2          | 0.6            | 1.1           |
| up to 64 bits | 10           | 6.7      | 7.0           | 8.1          | 5.8            | 3.5           |
| up to 64 bits | 100          | 7.5      | 9.4           | 9.3          | 55.9           | 20.4          |
| u128          | 1            | 6.7      | 8.9           | 9.7          | 5.3            | 6.2           |
| u128          | 10           | 6.8      | 12.2          | 9.5          | 53.7           | 10.4          |
| u128          | 100          | 7.7      | 14.3          | 11.7         | 538.0          | 49.5          |

### `opt-level = s`

| Conversions   | Uses of each | ns, none | ns, `inlined` | ns, `called` | KiB, `inlined` | KiB, `called` |
| ------------- | ------------ | -------- | ------------- | ------------ | -------------- | ------------- |
| up to 64 bits | 1            | 6.5      | 7.0           | 7.5          | 0.5            | 0.8           |
| up to 64 bits | 10           | 6.7      | 7.3           | 8.0          | 5.2            | 1.6           |
| up to 64 bits | 100          | 7.5      | 9.8           | 9.3          | 51.8           | 10.8          |
| u128          | 1            | 6.6      | 10.8          | 11.6         | 4.5            | 5.2           |
| u128          | 10           | 6.8      | 13.9          | 11.8         | 45.4           | 8.4           |
| u128          | 100          | 7.9      | 18.3          | 13.6         | 454.0          | 40.6          |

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
