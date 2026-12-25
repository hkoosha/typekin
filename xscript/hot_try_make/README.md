# Inlining `hot::FieldReader::try_make`

`typekin_proof::internal::hot::FieldReader::try_make` checks a field of a nightly packed record: it turns the `Option`
of the field type's `read` into a `Result`. This asks whether `#[inline(always)]` on it is worth anything.

## Findings

A call takes up to 3 times as long, and inlining is not even bigger: 11 against 21 instructions for 4 fields.

## Results

Measured on 2026-12-25, on an AMD Ryzen 9 9950X3D2 with `rustc 1.103.0-nightly`, x86-64. Nanoseconds per call, the best
of 45 rounds.

`inlined` is the function as it is. `called` calls a copy of it that all callers share. The instructions are those of
the calling function; those of code that calls share are in the last row.

### `opt-level = 3`

| Case                | ns, `inlined` | ns, `called` | instructions, `inlined` | instructions, `called` |
| ------------------- | ------------- | ------------ | ----------------------- | ---------------------- |
| 1 field             | 0.9           | 1.4          | 6                       | 6                      |
| 4 fields            | 1.1           | 2.9          | 11                      | 21                     |
| Shared by all cases |               |              | 0                       | 7                      |

### `opt-level = s`

| Case                | ns, `inlined` | ns, `called` | instructions, `inlined` | instructions, `called` |
| ------------------- | ------------- | ------------ | ----------------------- | ---------------------- |
| 1 field             | 1.1           | 1.4          | 6                       | 6                      |
| 4 fields            | 0.9           | 2.9          | 12                      | 19                     |
| Shared by all cases |               |              | 0                       | 7                      |

## Run it

```sh
python3 xscript/hot_try_make/inline.py
```

[`inline.py`](inline.py) builds this checkout's `typekin-proof` as it is, and against it the callers in
[`inline.rs`](inline.rs), once with a wrapper around the function that is never inlined. `--toolchain` and `--levels`
select the compiler and the `opt-level`s.

Differences below about 0.6 ns are noise.
