#!/usr/bin/env python3
"""The measurement of the code a typekin type emits once instead of per site
(ADR 0001's shared validation, ADR 0026's `Within` check, ADR 0024's provided
`Make` methods): consumer `cargo check` time and typekin's expansion size.

For each shape it writes a library crate under
`target/shared_bench/<label>/` per typekin to compare, and alternates the
timed runs between them, so that machine load changes both alike. Run it on
the commit before the change and on the change:

    git archive <before> | tar -x -C /tmp/typekin-before
    python3 xscript/benchmarks/shared_bench.py \
        --typekin before=/tmp/typekin-before --typekin after=.

Shapes:
- `roster`: 100 `#[typekin::integral(domain = {..})] struct T(u32)`, each
  domain a roster of the same 200 values;
- `range`: 100 such types with `domain = 1..=1000`;
- `within`: 10 targets on `u32` with a 31-conjunct domain
  (`0..=1_000_000 & !{a} & …`) and 10 `Within` friends each, the 10
  sources (`domain = 1..=10`) declared once;
- `make`: 100 types with `domain = 1..=1000` and five primitive `Make`
  friends (`u8`, `u16`, `i8`, `i16`, `i32`).

Measured per crate, with dependencies already built:
- `cargo +nightly check` wall time after touching `lib.rs`, the least and
  the median of `--runs`;
- the expansion of `#[typekin::integral]` from `-Zmacro-stats`: lines and
  bytes over the whole crate.
"""

import argparse
import random
import shutil
import statistics
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
COUNT = 100
TARGETS = 10
FRIENDS = 10
MAKE_FRIENDS = ["u8", "u16", "i8", "i16", "i32"]


def roster(rng: random.Random) -> str:
    values = sorted(rng.sample(range(1, 100_000), 200))
    domain = "{" + ", ".join(str(it) for it in values) + "}"
    return "\n".join(
        f"#[typekin::integral(domain = {domain})]\npub struct T{it}(u32);\n"
        for it in range(COUNT)
    )


def one_range(_: random.Random) -> str:
    return "\n".join(
        f"#[typekin::integral(domain = 1..=1000)]\npub struct T{it}(u32);\n"
        for it in range(COUNT)
    )


def within(rng: random.Random) -> str:
    holes = sorted(rng.sample(range(11, 1000), 30))
    domain = "0..=1_000_000 & " + " & ".join(f"!{{{it}}}" for it in holes)
    sources = "".join(
        f"#[typekin::integral(domain = 1..=10)]\npub struct S{it}(u32);\n"
        for it in range(FRIENDS)
    )
    friends = ", ".join(f"Within for S{it}" for it in range(FRIENDS))
    targets = "\n".join(
        f"#[typekin::integral(domain = {domain}, friend = [{friends}])]\n"
        f"pub struct T{it}(u32);\n"
        for it in range(TARGETS)
    )
    return sources + targets


def make(_: random.Random) -> str:
    friends = ", ".join(f"Make for {it}" for it in MAKE_FRIENDS)
    return "\n".join(
        f"#[typekin::integral(domain = 1..=1000, friend = [{friends}])]\n"
        f"pub struct T{it}(u32);\n"
        for it in range(COUNT)
    )


SHAPES = {
    "roster": roster,
    "range": one_range,
    "within": within,
    "make": make,
}


def write_crate(
    work: Path,
    typekin: Path,
    shape: str,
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
    source = SHAPES[shape](random.Random(7))
    (crate / "src" / "lib.rs").write_text(f"#![allow(dead_code)]\n{source}")
    return crate


def cargo(
    work: Path,
    crate: Path,
    *args: str,
    rustc: tuple[str, ...] = (),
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
    return subprocess.run(command, check=True, capture_output=True, text=True)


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
) -> tuple[str, str]:
    """`#[typekin::integral]`'s lines and bytes from `-Zmacro-stats`."""
    (crate / "src" / "lib.rs").touch()
    output = cargo(work, crate, "rustc", "--lib", rustc=("-Zmacro-stats",))
    for line in output.stderr.splitlines():
        fields = line.split()
        if len(fields) > 6 and fields[1] == "#[typekin::integral]":
            return fields[3], fields[5]
    raise RuntimeError(f"no typekin expansion in {crate}")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--typekin",
        action="append",
        required=True,
        help="LABEL=PATH, a typekin checkout to measure; repeat to compare",
    )
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--shape", action="append", choices=SHAPES)
    args = parser.parse_args()
    sides = []
    for it in args.typekin:
        label, path = it.split("=", 1)
        sides.append((label, Path(path).resolve()))
    print(
        "| shape | typekin | `check` least s | `check` median s | "
        "expansion lines | expansion bytes |"
    )
    print("| --- | --- | --- | --- | --- | --- |")
    for shape in args.shape or SHAPES:
        crates = []
        for label, path in sides:
            work = ROOT / "target" / "shared_bench" / label
            crate = write_crate(work, path, shape)
            cargo(work, crate, "check")
            crates.append((label, work, crate))
        times = {label: [] for label, _, _ in crates}
        for _ in range(args.runs):
            for label, work, crate in crates:
                times[label].append(checked(work, crate))
        for label, work, crate in crates:
            lines, size = expansion(work, crate)
            runs = times[label]
            print(
                f"| {shape} | {label} | {min(runs):.2f} | "
                f"{statistics.median(runs):.2f} | {lines} | {size} |",
                flush=True,
            )


if __name__ == "__main__":
    main()
