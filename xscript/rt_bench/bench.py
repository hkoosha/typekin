#!/usr/bin/env python3
"""The ADR 0038 gate: the same crate of N integer wrappers built without and
with `with = rt`.

For each N it writes two binary crates under `target/rt_bench/` that differ
only in `with = rt` and the prelude import, sharing one target directory so
that typekin itself is built once. Every type is used by `main`, through
`black_box`, so a release build keeps what each type needs.

Measured per crate, with dependencies already built:
- `cargo check` and `cargo build --release` wall time after touching
  `main.rs` (the median of `--runs`);
- the stripped release binary and its `.text` section;
- the typekin expansion (`expandem --fix`): bytes and non-blank lines.

Run from the repository root: `python3 xscript/rt_bench/bench.py 50 200`.
"""

import argparse
import shutil
import statistics
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "target" / "rt_bench"

# (macro, raw type, domain or None): the declarations cycle through these.
SHAPES = [
    ("integral", "u32", None),
    ("integral", "u16", "1..=1000"),
    ("integral", "i32", "-100..=100"),
    ("integral", "u8", "..=100"),
    ("integral", "u64", "1.."),
    ("sequential", "u32", "1..=1000000"),
    ("sequential", "i64", None),
    ("wrapping", "u16", None),
    ("circular", "u32", None),
    ("delta", "i32", None),
    ("point", "u64", None),
    ("counter", "u32", "1.."),
    ("counter", "u16", "1..=1000"),
]


def declaration(index: int, rt: bool) -> str:
    """One wrapper and a function that uses it."""
    macro, raw, domain = SHAPES[index % len(SHAPES)]
    keys = []
    if domain is not None:
        keys.append(f"domain = {domain}")
    if rt:
        keys.append("with = rt")
    attribute = f"#[typekin::{macro}({', '.join(keys)})]"
    name = f"T{index}"
    uses = [
        f"let it = {name}::try_make(black_box(1 as {raw})).ok()?;",
        "let mut sum = it.try_into_u8().is_ok() as u64;",
    ]
    # Restricted profiles do not expose the bit forwards. Use a checked
    # operator on validated integers without opting into extra forward groups.
    if macro in ("integral", "wrapping"):
        uses.append("sum += it.count_ones() as u64;")
        uses.append("sum += it.leading_zeros() as u64;")
    if macro == "integral" and domain is not None:
        uses.append(
            "sum += it.checked_add(black_box(it)).is_some() as u64;"
        )
    if macro == "counter":
        uses.append("sum += it.checked_next().is_some() as u64;")
    body = "\n    ".join(uses)
    return f"""{attribute}
pub struct {name}({raw});

#[inline(never)]
fn use_{index}() -> Option<u64> {{
    {body}
    return Some(sum);
}}
"""


def source(count: int, rt: bool) -> str:
    prelude = "use typekin::rt::prelude::*;\n" if rt else ""
    items = "\n".join(declaration(it, rt) for it in range(count))
    calls = "\n    ".join(
        f"total += use_{it}().unwrap_or(0);" for it in range(count)
    )
    return f"""#![allow(dead_code, clippy::needless_return)]

use std::hint::black_box;
{prelude}
{items}
fn main() {{
    let mut total = 0u64;
    {calls}
    println!("{{total}}");
}}
"""


def manifest(name: str, rt: bool) -> str:
    features = ', features = ["rt"]' if rt else ""
    return f"""[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
typekin = {{ path = "{ROOT / 'typekin'}"{features} }}

[profile.release]
strip = true
"""


def write_crate(count: int, rt: bool) -> Path:
    name = f"bench_{'rt' if rt else 'inline'}_{count}"
    crate = WORK / name
    if crate.exists():
        shutil.rmtree(crate)
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text(manifest(name, rt))
    (crate / "src" / "main.rs").write_text(source(count, rt))
    return crate


def cargo(crate: Path, *args: str) -> float:
    """Wall time of one cargo command in `crate`."""
    command = [
        "cargo",
        "+nightly",
        *args,
        "--offline",
        "--quiet",
        "--manifest-path",
        str(crate / "Cargo.toml"),
        "--target-dir",
        str(WORK / "target"),
    ]
    start = time.perf_counter()
    subprocess.run(command, check=True)
    return time.perf_counter() - start


def timed(crate: Path, runs: int, *args: str) -> float:
    """The median wall time of `args` after touching `main.rs`."""
    cargo(crate, *args)
    times = []
    for _ in range(runs):
        (crate / "src" / "main.rs").touch()
        times.append(cargo(crate, *args))
    return statistics.median(times)


def text_size(binary: Path) -> int:
    output = subprocess.run(
        ["size", "-A", str(binary)], check=True, capture_output=True, text=True
    ).stdout
    for line in output.splitlines():
        fields = line.split()
        if fields and fields[0] == ".text":
            return int(fields[1])
    raise RuntimeError(f"no .text in {binary}")


def expansion(crate: Path) -> tuple[int, int]:
    output = subprocess.run(
        ["expandem", "--fix", str(crate / "src" / "main.rs"), "typekin::**"],
        check=True,
        capture_output=True,
        text=True,
        cwd=crate,
    ).stdout
    lines = sum(1 for line in output.splitlines() if line.strip())
    return len(output.encode()), lines


def measure(count: int, rt: bool, runs: int) -> dict:
    crate = write_crate(count, rt)
    check = timed(crate, runs, "check")
    release = timed(crate, runs, "build", "--release")
    binary = WORK / "target" / "release" / crate.name
    expanded_bytes, expanded_lines = expansion(crate)
    return {
        "check": check,
        "release": release,
        "binary": binary.stat().st_size,
        "text": text_size(binary),
        "expanded_bytes": expanded_bytes,
        "expanded_lines": expanded_lines,
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("counts", type=int, nargs="+")
    parser.add_argument("--runs", type=int, default=3)
    args = parser.parse_args()
    print(
        "| N | variant | `check` s | `build --release` s | binary B | "
        "`.text` B | expansion B | expansion lines |"
    )
    print("| --- | --- | --- | --- | --- | --- | --- | --- |")
    for count in args.counts:
        for rt in (False, True):
            it = measure(count, rt, args.runs)
            variant = "rt" if rt else "inline"
            print(
                f"| {count} | {variant} | {it['check']:.2f} | "
                f"{it['release']:.2f} | {it['binary']} | {it['text']} | "
                f"{it['expanded_bytes']} | {it['expanded_lines']} |",
                flush=True,
            )


if __name__ == "__main__":
    main()
