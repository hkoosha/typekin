#!/usr/bin/env python3
"""The ADR 0020 measurement: what one concrete `core::ops` impl per
right-hand side costs against one blanket impl per operator.

For each shape and N it writes a binary crate of N wrappers under
`target/rhs_bench/<label>/`, against the typekin at `--typekin` (default:
this repository). Run it once on the commit before the change and once on
the change, with distinct labels, and compare the two tables:

    git archive <before> | tar -x -C /tmp/typekin-before
    python3 xscript/rhs_bench.py 200 --label before \
        --typekin /tmp/typekin-before
    python3 xscript/rhs_bench.py 200 --label after

Shapes, each wrapper used by `main` through `black_box` with every
right-hand side it has:
- `default`: `#[typekin::integral] struct T(u32)`, whose right-hand sides
  are `Self` and its own primitive;
- `friends`: the same with four typekin `Math` friends (`F(u8)`, each
  declared beside it), so six right-hand sides;
- `generic`: `struct T<D>(u32)`, its own `Math` friend.

Measured per crate, with dependencies already built:
- `cargo check` and `cargo build --release` wall time after touching
  `main.rs` (the median of `--runs`);
- the stripped release binary's `.text` section;
- the typekin expansion (`expandem --fix`): bytes and non-blank lines.
"""

import argparse
import shutil
import statistics
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FRIENDS = 4


def attribute(facet: bool, *keys: str) -> str:
    if facet:
        keys = (*keys, "with = external")
    args = f"({', '.join(keys)})" if keys else ""
    return f"#[typekin::integral{args}]"


def default(index: int, facet: bool) -> str:
    name = f"T{index}"
    return f"""{attribute(facet)}
pub struct {name}(u32);

#[inline(never)]
fn use_{index}() -> u64 {{
    let it = {name}::make(black_box(3));
    let it = it + it - {name}::make(1) + black_box(2u32);
    let it = (it * black_box(2u32)) & it;
    return it.raw() as u64;
}}
"""


def friends(index: int, facet: bool) -> str:
    name = f"T{index}"
    sources = [f"F{index}_{it}" for it in range(FRIENDS)]
    declared = "\n".join(
        f"{attribute(facet)}\npub struct {it}(u8);\n" for it in sources
    )
    friend = ", ".join(f"_({it})" for it in sources)
    adds = "\n    ".join(
        f"let it = it + {it}::make(black_box({k} as u8));"
        for k, it in enumerate(sources)
    )
    return f"""{declared}
{attribute(facet, f"friend = [{friend}]")}
pub struct {name}(u32);

#[inline(never)]
fn use_{index}() -> u64 {{
    let it = {name}::make(black_box(3));
    let it = it + it + black_box(2u32);
    {adds}
    return it.raw() as u64;
}}
"""


def generic(index: int, facet: bool) -> str:
    name = f"T{index}"
    return f"""{attribute(facet)}
pub struct {name}<D>(u32);

#[inline(never)]
fn use_{index}() -> u64 {{
    let it = {name}::<u8>::make(black_box(3));
    let it = it + it - {name}::make(1) + black_box(2u32);
    let it = (it * black_box(2u32)) & it;
    return it.raw() as u64;
}}
"""


SHAPES = {
    "default": default,
    "friends": friends,
    "generic": generic,
}


def source(
    shape: str,
    count: int,
    facet: bool,
) -> str:
    items = "\n".join(SHAPES[shape](it, facet) for it in range(count))
    calls = "\n    ".join(f"total += use_{it}();" for it in range(count))
    return f"""#![allow(dead_code, clippy::needless_return)]

use std::hint::black_box;

{items}
fn main() {{
    let mut total = 0u64;
    {calls}
    println!("{{total}}");
}}
"""


def manifest(
    name: str,
    typekin: Path,
    facet: bool,
) -> str:
    features = ', features = ["facet"]' if facet else ""
    return f"""[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
typekin = {{ path = "{typekin / 'typekin'}"{features} }}

[profile.release]
strip = true
"""


def write_crate(
    work: Path,
    typekin: Path,
    shape: str,
    count: int,
    facet: bool,
) -> Path:
    name = f"bench_{shape}_{count}"
    crate = work / name
    if crate.exists():
        shutil.rmtree(crate)
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text(manifest(name, typekin, facet))
    (crate / "src" / "main.rs").write_text(source(shape, count, facet))
    return crate


def cargo(
    work: Path,
    crate: Path,
    *args: str,
) -> float:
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
        str(work / "target"),
    ]
    start = time.perf_counter()
    subprocess.run(command, check=True)
    return time.perf_counter() - start


def timed(
    work: Path,
    crate: Path,
    runs: int,
    *args: str,
) -> float:
    """The median wall time of `args` after touching `main.rs`."""
    cargo(work, crate, *args)
    times = []
    for _ in range(runs):
        (crate / "src" / "main.rs").touch()
        times.append(cargo(work, crate, *args))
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
        cwd=crate,
    ).stdout
    return len(output), sum(1 for line in output.splitlines() if line.strip())


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("counts", type=int, nargs="+")
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--label", default="current")
    parser.add_argument("--facet", action="store_true", help="use facet-backed wrappers")
    parser.add_argument("--typekin", type=Path, default=ROOT)
    args = parser.parse_args()
    work = ROOT / "target" / "rhs_bench" / args.label
    print(
        "| shape | N | `check` s | `build --release` s | `.text` B | "
        "expansion B | expansion lines |"
    )
    print("| --- | --- | --- | --- | --- | --- | --- |")
    for count in args.counts:
        for shape in SHAPES:
            crate = write_crate(work, args.typekin.resolve(), shape, count, args.facet)
            check = timed(work, crate, args.runs, "check")
            release = timed(work, crate, args.runs, "build", "--release")
            binary = work / "target" / "release" / crate.name
            size, lines = expansion(crate)
            print(
                f"| {shape} | {count} | {check:.2f} | {release:.2f} | "
                f"{text_size(binary)} | {size} | {lines} |",
                flush=True,
            )


if __name__ == "__main__":
    main()
