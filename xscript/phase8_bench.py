#!/usr/bin/env python3
"""The FIX_UB §2.1 harness for the surface cuts of 2026-12-12 (ADR 0022's
opt-in `core_*` groups and dropped `lo`/`hi` halves, ADR 0028's bitflag value
type, ADR 0004's float constants, ADR 0012's `Wrapping` storage and enum cap,
ADR 0024's `extra_caps`): consumer `cargo check` time and typekin's
expansion size, per shape of declarations.

For each shape it writes a library crate under
`target/phase8_bench/<label>/` per typekin to compare, checks each once
(dependencies built), then runs `--runs` rounds that `touch` `lib.rs` and
time `cargo +nightly check` on every crate in turn, so that machine load
changes all of them alike. A shape a typekin rejects (a flag it does not
know, a key it removed) prints `rejected` with rustc's first error.

A cut that a flag turns back on is measured on one tree, the shape against
its `_core*` twin. A cut that cannot be turned back on is measured between
the commit before and the commit after it:

    git archive cf7f0a0 | tar -x -C /tmp/typekin-before
    git archive 0720b2a | tar -x -C /tmp/typekin-after
    python3 xscript/phase8_bench.py --runs 5 \
        --typekin before=/tmp/typekin-before \
        --typekin after=/tmp/typekin-after --typekin current=.

`--expand` measures nothing: it writes the expansion of one declaration of
each shape (`-Zunpretty=expanded`) to
`target/phase8_bench/<label>/<shape>.expanded.rs` and prints its bytes and
its `fn` and `impl` counts, so the share of a removed item (the seven float
constants, `lo16`/`hi16`) can be read off the before side.

Shapes (100 declarations unless noted):
- `int`: `#[typekin::integral] struct T(u32)`;
- `int_wrapping`, `int_saturating`, `int_overflowing`, `int_strict`: the
  same with `overlay = core_overflow`, and `without` for all but one part;
- `int_core4`: the same with all four parts;
- `valid`: `integral(domain = 1..=N)` on `u32`, `valid_core4` the same
  with the four parts;
- `float`: `#[typekin::ieee_float] struct F(f64)`;
- `bitflag`: 200 `#[typekin::bitflag(repr = u8)]` enums of three
  variants;
- `wrapping`: `#[typekin::wrapping] struct W(u32)`;
- `enum256`, `enum4096`: 20 `integral(domain = ..=255 | ..=4095,
  overlay = [enum_storage, unsafe])` on `u16`;
- `friends`: standalone `#[typekin::friend]` with one `Make` and `Bit`
  friend, `friends_caps` the same with `extra_caps = [Extra]`.

Measured per crate:
- `cargo +nightly check` wall time after touching `lib.rs`, the least and
  the median of `--runs`;
- every `#[typekin::*]` expansion from `-Zmacro-stats`: lines and bytes
  over the whole crate.
"""

import argparse
import re
import shutil
import statistics
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
COUNT = 100
GROUPS = ["core_wrapping", "core_saturating", "core_overflowing", "core_strict"]


def only(group: str) -> str:
    """The settings that turn on only this part of `core_overflow`."""
    others = ", ".join(it for it in GROUPS if it != group)
    return f"overlay = core_overflow, without = [{others}]"


def integral(settings: str):
    return lambda it: f"#[typekin::integral{settings}]\npub struct T{it}(u32);\n"


def valid(settings: str):
    return lambda it: (
        f"#[typekin::integral(domain = 1..={it + 2}{settings})]\n"
        f"pub struct V{it}(u32);\n"
    )


def enum_storage(hull: int):
    return lambda it: (
        f"#[typekin::integral(domain = ..={hull - 1}, overlay = [enum_storage, unsafe])]\n"
        f"pub struct E{it}(u16);\n"
    )


def friends(extra: str):
    return lambda it: (
        f"pub struct S{it}(u32);\n"
        f"fn conv{it}(it: S{it}) -> u32 {{\n    return it.0;\n}}\n"
        f"#[typekin::friend(relation = u32, "
        f"mapped = Make + Bit for conv{it}(S{it}){extra}, scope = m{it})]\n"
        f"pub struct T{it}(u32);\n"
        f"impl T{it} {{\n    fn of_parts(it: u32) -> Self {{\n"
        f"        return Self(it);\n    }}\n}}\n"
    )


# Each shape: how many declarations, and the source of the `it`th.
SHAPES = {
    "int": (COUNT, integral("")),
    **{
        f"int_{group.removeprefix('core_')}": (
            COUNT,
            integral(f"({only(group)})"),
        )
        for group in GROUPS
    },
    "int_core4": (COUNT, integral("(overlay = core_overflow)")),
    "valid": (COUNT, valid("")),
    "valid_core4": (COUNT, valid(", overlay = core_overflow")),
    "float": (
        COUNT,
        lambda it: f"#[typekin::ieee_float]\npub struct F{it}(f64);\n",
    ),
    "bitflag": (
        200,
        lambda it: f"#[typekin::bitflag(repr = u8)]\n"
        f"pub enum B{it} {{ A = 1, B = 2, C = 4 }}\n",
    ),
    "wrapping": (
        COUNT,
        lambda it: f"#[typekin::wrapping]\npub struct W{it}(u32);\n",
    ),
    "enum256": (20, enum_storage(256)),
    "enum4096": (20, enum_storage(4096)),
    "friends": (COUNT, friends("")),
    "friends_caps": (COUNT, friends(", extra_caps = [Extra]")),
}


def write_crate(
    work: Path,
    typekin: Path,
    shape: str,
    count: int,
) -> Path:
    name = f"bench_{shape}"
    crate = work / name
    if crate.exists():
        shutil.rmtree(crate)
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text(f"""[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
typekin = {{ path = "{typekin / 'typekin'}" }}
""")
    lock = typekin / "Cargo.lock"
    if lock.exists():
        shutil.copy(lock, crate / "Cargo.lock")
    item = SHAPES[shape][1]
    source = "".join(item(it) for it in range(count))
    (crate / "src" / "lib.rs").write_text(f"#![allow(dead_code)]\n{source}")
    return crate


def cargo(
    work: Path,
    crate: Path,
    *args: str,
    rustc: tuple[str, ...] = (),
    check: bool = True,
) -> subprocess.CompletedProcess:
    """`cargo +nightly ARGS` in `crate`, passing `rustc` on to rustc."""
    command = [
        "cargo",
        "+nightly",
        *args,
        "--offline",
        "--quiet",
        "--manifest-path",
        str(crate / "Cargo.toml"),
        "--target-dir",
        str(work / "target"),
    ]
    if rustc:
        command += ["--", *rustc]
    return subprocess.run(command, check=check, capture_output=True, text=True)


def checked(
    work: Path,
    crate: Path,
) -> float:
    """Wall time of `cargo check` after touching `lib.rs`."""
    (crate / "src" / "lib.rs").touch()
    start = time.perf_counter()
    cargo(work, crate, "check")
    return time.perf_counter() - start


def expansion(
    work: Path,
    crate: Path,
) -> tuple[int, int]:
    """Lines and bytes of every `#[typekin::*]` from `-Zmacro-stats`."""
    (crate / "src" / "lib.rs").touch()
    output = cargo(work, crate, "rustc", "--lib", rustc=("-Zmacro-stats",))
    lines = 0
    size = 0
    for line in output.stderr.splitlines():
        fields = line.split()
        if len(fields) > 6 and fields[1].startswith("#[typekin::"):
            lines += int(fields[3].replace("_", ""))
            size += int(fields[5].replace("_", ""))
    if size == 0:
        raise RuntimeError(f"no typekin expansion in {crate}")
    return lines, size


def first_error(stderr: str) -> str:
    for line in stderr.splitlines():
        if line.startswith("error"):
            return line
    return stderr.strip().splitlines()[-1]


def expand(
    sides: list[tuple[str, Path]],
    shapes: list[str],
) -> None:
    """One declaration of each shape, expanded, per typekin."""
    print("| shape | typekin | bytes | `fn` | `impl` |")
    print("| --- | --- | --- | --- | --- |")
    for shape in shapes:
        for label, path in sides:
            work = ROOT / "target" / "phase8_bench" / label
            crate = write_crate(work, path, shape, 1)
            output = cargo(
                work,
                crate,
                "rustc",
                "--lib",
                rustc=("-Zunpretty=expanded",),
                check=False,
            )
            if output.returncode != 0:
                print(f"| {shape} | {label} | rejected | | |")
                continue
            text = output.stdout
            (work / f"{shape}.expanded.rs").write_text(text)
            fns = len(re.findall(r"\bfn \w+", text))
            impls = len(re.findall(r"\bimpl\b", text))
            print(f"| {shape} | {label} | {len(text)} | {fns} | {impls} |")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--typekin",
        action="append",
        required=True,
        help="LABEL=PATH, a typekin checkout to measure; repeat to compare",
    )
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--shape", action="append", choices=SHAPES)
    parser.add_argument("--expand", action="store_true")
    args = parser.parse_args()
    sides = []
    for it in args.typekin:
        label, path = it.split("=", 1)
        sides.append((label, Path(path).resolve()))
    shapes = args.shape or list(SHAPES)
    if args.expand:
        expand(sides, shapes)
        return
    crates = []
    rejected = []
    for shape in shapes:
        for label, path in sides:
            work = ROOT / "target" / "phase8_bench" / label
            crate = write_crate(work, path, shape, SHAPES[shape][0])
            built = cargo(work, crate, "check", check=False)
            if built.returncode == 0:
                crates.append((shape, label, work, crate))
            else:
                rejected.append((shape, label, first_error(built.stderr)))
    times = {(shape, label): [] for shape, label, _, _ in crates}
    for _ in range(args.runs):
        for shape, label, work, crate in crates:
            times[shape, label].append(checked(work, crate))
    print(
        "| shape | typekin | `check` least s | `check` median s | "
        "expansion lines | expansion bytes |"
    )
    print("| --- | --- | --- | --- | --- | --- |")
    for shape, label, work, crate in crates:
        lines, size = expansion(work, crate)
        runs = times[shape, label]
        print(
            f"| {shape} | {label} | {min(runs):.2f} | "
            f"{statistics.median(runs):.2f} | {lines} | {size} |",
            flush=True,
        )
    for shape, label, error in rejected:
        print(f"| {shape} | {label} | rejected: {error} | | | |")


if __name__ == "__main__":
    main()
