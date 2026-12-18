#!/usr/bin/env python3
"""The ADR 0038 measurement of consumer `cargo check` cost for `Within`
and `Rescale`: compare targets that used to emit the engines with targets
calling the shared engines in `typekin-proof`.

For each shape it writes a library crate of N targets under
`target/engine_bench/<label>/`, against the typekin at `--typekin` (default:
this repository), sharing one target directory so that typekin itself is
built once. Run it once on the commit before a change and once on the
change, with distinct labels, and compare the two tables:

    git archive <before> | tar -x -C /tmp/typekin-before
    python3 xscript/engine_bench/bench.py 100 --label before \
        --typekin /tmp/typekin-before
    python3 xscript/engine_bench/bench.py 100 --label after

Shapes, N targets each beside one shared source `Src(u8)` with
`domain = 1..=50`:
- `within_wrapper`: `T(u16)`, `domain = ..=100`, `friend = _(Src) -> Within`
  (the subset check);
- `within_refine`: `T(u16)`, `domain = ..=100`,
  `refine = [domain = ..=200, valid = small]`, no friend (a `refine` proof:
  the message helpers only);
- `rescale_wrapper`: `T(u8)`, `domain = ..=100`, `friend = _(Src) -> Rescale`
  (the hull and the map, and the message helpers);
- `rescale_primitive`: `T(u8)`, `domain = ..=100`,
  `friend = _(u16) -> Rescale` (the map only);
- `packed`: a `#[typekin::packed(repr = u16)]` record with one `Src` field
  and one `bool` (the fit proof).

Measured per crate, with dependencies already built:
- `cargo check` wall time after touching `lib.rs` (the least of `--runs`);
- the typekin expansion (`expandem --fix`): bytes and non-blank lines.
"""

import argparse
import shutil
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

SOURCE = """#[typekin::integral(domain = 1..=50)]
pub struct Src(u8);

pub const fn small(value: u16) -> bool {
    return value <= 100;
}
"""


def within_wrapper(index: int) -> str:
    return f"""#[typekin::integral(domain = ..=100, friend = _(Src) -> Within)]
pub struct T{index}(u16);
"""


def within_refine(index: int) -> str:
    return f"""#[typekin::integral(
    domain = ..=100,
    refine = [domain = ..=200, valid = small],
)]
pub struct T{index}(u16);
"""


def rescale_wrapper(index: int) -> str:
    return f"""#[typekin::integral(domain = ..=100, friend = _(Src) -> Rescale)]
pub struct T{index}(u8);
"""


def rescale_primitive(index: int) -> str:
    return f"""#[typekin::integral(domain = ..=100, friend = _(u16) -> Rescale)]
pub struct T{index}(u8);
"""


def packed(index: int) -> str:
    return f"""#[typekin::packed(repr = u16)]
pub struct T{index} {{
    #[bits(0..6)]
    pub level: Src,
    #[bit(6)]
    pub on: bool,
}}
"""


SHAPES = {
    "within_wrapper": within_wrapper,
    "within_refine": within_refine,
    "rescale_wrapper": rescale_wrapper,
    "rescale_primitive": rescale_primitive,
    "packed": packed,
}


def manifest(
    name: str,
    typekin: Path,
) -> str:
    return f"""[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
typekin = {{ path = "{typekin / 'typekin'}" }}
"""


def write_crate(
    work: Path,
    typekin: Path,
    shape: str,
    count: int,
) -> Path:
    name = f"bench_{shape}_{count}"
    crate = work / name
    if crate.exists():
        shutil.rmtree(crate)
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text(manifest(name, typekin))
    items = "\n".join(SHAPES[shape](it) for it in range(count))
    (crate / "src" / "lib.rs").write_text(
        f"#![allow(dead_code)]\n\n{SOURCE}\n{items}"
    )
    return crate


def check(
    work: Path,
    crate: Path,
) -> float:
    """Wall time of one `cargo check` in `crate`."""
    command = [
        "cargo",
        "+nightly",
        "check",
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


def best_check(
    work: Path,
    crate: Path,
    runs: int,
) -> float:
    """The least `cargo check` time after touching `lib.rs`."""
    check(work, crate)
    times = []
    for _ in range(runs):
        (crate / "src" / "lib.rs").touch()
        times.append(check(work, crate))
    return min(times)


def expansion(crate: Path) -> tuple[int, int]:
    """The typekin expansion's bytes and non-blank lines."""
    output = subprocess.run(
        ["expandem", "--fix", str(crate / "src" / "lib.rs"), "typekin::**"],
        check=True,
        capture_output=True,
        text=True,
        cwd=crate,
    ).stdout
    lines = sum(1 for line in output.splitlines() if line.strip())
    return len(output.encode()), lines


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("counts", type=int, nargs="+")
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--label", default="current")
    parser.add_argument("--typekin", type=Path, default=ROOT)
    parser.add_argument("--shapes", nargs="*", default=list(SHAPES))
    args = parser.parse_args()
    work = ROOT / "target" / "engine_bench" / args.label
    print("| shape | N | `check` s | expansion B | expansion lines |")
    print("| --- | --- | --- | --- | --- |")
    for count in args.counts:
        for shape in args.shapes:
            crate = write_crate(work, args.typekin.resolve(), shape, count)
            seconds = best_check(work, crate, args.runs)
            size, lines = expansion(crate)
            print(
                f"| {shape} | {count} | {seconds:.2f} | {size} | {lines} |",
                flush=True,
            )


if __name__ == "__main__":
    main()
