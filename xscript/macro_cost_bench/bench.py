#!/usr/bin/env python3
"""Consumer compile time of typekin declarations: the harness behind the
macro-cost evidence of ADR 0003 (shared per-width analysis, memoized
forms), ADR 0004 (float extremes), ADR 0020 (friend slots without a friend),
ADR 0038 (the engines' inline source), and the `build-override` tip of
`typekin/src/lib.rs`.

For each case it writes a library crate under
`target/macro_cost_bench/<label>/` against the typekin at `--typekin`
(default: this repository), builds its dependencies once, then `touch`es
`lib.rs` and runs `cargo +nightly rustc --profile check -- -Ztime-passes`
`--runs` times. It prints, per column, the best of the runs: the wall time,
`macro_expand_crate` (typekin's own work), and `coherence_checking`. Run it on the
commit before a change and on the change, with distinct labels, and compare
the tables:

    git archive <before> | tar -x -C /tmp/typekin-before
    python3 xscript/macro_cost_bench/bench.py --label before \
        --typekin /tmp/typekin-before
    python3 xscript/macro_cost_bench/bench.py --label after

`--opt3` adds `[profile.dev.build-override] opt-level = 3` to each crate,
which builds the proc macro optimized; compare it with a run without.
`--cases` picks cases by name.

Cases (u32 unless noted):
- `bitflag200`: 200 `#[typekin::bitflag(repr = u8)]` enums of three
  variants;
- `u32v100`: 100 `integral(domain = 1..=N)`;
- `sat100`: 100 `saturating(domain = 1..=N)`, whose primitive is no `Math`
  friend;
- `range60`: 60 `integral(domain = 1..=N)`;
- `lens60`: 60 `integral` with a lens union,
  `(rem_euclid(1000) in ..=K) | (abs_diff(500000) in ..=3)`;
- `within100`: one `Src(u8)` and 100 targets `u16` with
  `friend = _(Src) -> Within`;
- `roster2000`, `roster8000`: one `integral` whose domain is a set of 2000
  or 8000 distinct values;
- `float4800`: one `f64` `float` whose domain is a union of 4800 intervals.

The shapes of the binding release (ADR 0001), 100 each:
- `int100`: `integral` without a domain;
- `float100`: `f64` `float(domain = 0.0..=N)`;
- `bitflag100`: `bitflag(repr = u8)` enums of three variants;
- `text100`: `String` `text` with `len` and `chars` constraints;
- `friend100`: `integral(domain = 1..=N)` with a `Make` friend of a caller
  type (`Imports::Block`, its scope split around the friend's items);
- `hole100`: `integral(domain = (1..=N) & !{3})`, whose validation writes
  `__value != 3`, so the expansion is written twice (`zz_quote::retrying`).

The closure-proof shapes of ADR 0005:
- `mul60`: 60 `integral(domain = mul(3) & ..=N)`, whose operations the
  congruence rules decide;
- `intervals200`: 10 `integral` whose domains are unions of 200 intervals,
  over the proof's work budget, so its operands are widened;
- `enum20`, `enum20prove`: 20 `u8` `integral(valid = is_even)` with a
  `const fn` callback, without and with `prove = [add, sub, mul, bitand,
  bitor, bitxor, shl]`, which rustc proves by enumeration.
"""

import argparse
import random
import re
import shutil
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def roster(count: int) -> str:
    values = sorted(random.Random(count).sample(range(4_000_000_000), count))
    return "{" + ", ".join(str(it) for it in values) + "}"


def float_union(count: int) -> str:
    return " | ".join(f"{2 * it}.0..={2 * it}.5" for it in range(count))


def repeat(
    count: int,
    item,
) -> str:
    return "".join(item(it) for it in range(count))


CASES = {
    "bitflag200": lambda: repeat(
        200,
        lambda it: f"#[typekin::bitflag(repr = u8)]\n"
        f"pub enum F{it} {{ A = 1, B = 2, C = 4 }}\n",
    ),
    "u32v100": lambda: repeat(
        100,
        lambda it: f"#[typekin::integral(domain = 1..={it + 2})]\n"
        f"pub struct W{it}(u32);\n",
    ),
    "sat100": lambda: repeat(
        100,
        lambda it: f"#[typekin::saturating(domain = 1..={it + 2})]\n"
        f"pub struct S{it}(u32);\n",
    ),
    "range60": lambda: repeat(
        60,
        lambda it: f"#[typekin::integral(domain = 1..={it + 2})]\n"
        f"pub struct R{it}(u32);\n",
    ),
    "lens60": lambda: repeat(
        60,
        lambda it: "#[typekin::integral(domain = (rem_euclid(1000) in "
        f"..={it % 10 + 1}) | (abs_diff(500000) in ..=3))]\n"
        f"pub struct L{it}(u32);\n",
    ),
    "within100": lambda: "#[typekin::integral(domain = ..=100)]\n"
    "pub struct Src(u8);\n"
    + repeat(
        100,
        lambda it: f"#[typekin::integral(domain = ..={it + 200}, "
        "friend = _(Src) -> Within)]\n"
        f"pub struct T{it}(u16);\n",
    ),
    "roster2000": lambda: f"#[typekin::integral(domain = {roster(2000)})]\n"
    "pub struct Ro(u32);\n",
    "roster8000": lambda: f"#[typekin::integral(domain = {roster(8000)})]\n"
    "pub struct Ro(u32);\n",
    "float4800": lambda: "#[typekin::float(domain = "
    f"{float_union(4800)})]\npub struct Fl(f64);\n",
    "int100": lambda: repeat(
        100,
        lambda it: f"#[typekin::integral]\npub struct I{it}(u32);\n",
    ),
    "float100": lambda: repeat(
        100,
        lambda it: f"#[typekin::float(domain = 0.0..={it + 2}.0)]\n"
        f"pub struct F{it}(f64);\n",
    ),
    "bitflag100": lambda: repeat(
        100,
        lambda it: f"#[typekin::bitflag(repr = u8)]\n"
        f"pub enum B{it} {{ A = 1, B = 2, C = 4 }}\n",
    ),
    "text100": lambda: repeat(
        100,
        lambda it: f"#[typekin::text(len = 1..={it + 2}, "
        "chars = ascii_alphanumeric)]\n"
        f"pub struct T{it}(String);\n",
    ),
    "friend100": lambda: "pub struct Src(pub u32);\n"
    "impl From<Src> for u32 { fn from(it: Src) -> u32 { it.0 } }\n"
    + repeat(
        100,
        lambda it: f"#[typekin::integral(domain = 1..={it + 2}, "
        "friend = _(Src) -> Make)]\n"
        f"pub struct G{it}(u32);\n",
    ),
    "hole100": lambda: repeat(
        100,
        lambda it: f"#[typekin::integral(domain = (1..={it + 5}) & !{{3}})]\n"
        f"pub struct H{it}(u32);\n",
    ),
    "mul60": lambda: repeat(
        60,
        lambda it: f"#[typekin::integral(domain = mul(3) & ..={3 * it + 30})]\n"
        f"pub struct M{it}(u32);\n",
    ),
    "intervals200": lambda: repeat(
        10,
        lambda it: "#[typekin::integral(domain = "
        + " | ".join(f"{10 * k + it}..={10 * k + it + 4}" for k in range(200))
        + f")]\npub struct V{it}(u32);\n",
    ),
    "enum20": lambda: ENUM_CALLBACK
    + repeat(
        20,
        lambda it: "#[typekin::integral(valid = is_even)]\n"
        f"pub struct E{it}(u8);\n",
    ),
    "enum20prove": lambda: ENUM_CALLBACK
    + repeat(
        20,
        lambda it: "#[typekin::integral(valid = is_even, prove = [add, sub, "
        "mul, bitand, bitor, bitxor, shl])]\n"
        f"pub struct E{it}(u8);\n",
    ),
}

ENUM_CALLBACK = "pub const fn is_even(value: u8) -> bool { value % 2 == 0 }\n"


def manifest(
    name: str,
    typekin: Path,
    opt3: bool,
) -> str:
    profile = ""
    if opt3:
        profile = "\n[profile.dev.build-override]\nopt-level = 3\n"
    return f"""[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
typekin = {{ path = "{typekin / 'typekin'}" }}
{profile}"""


def write_crate(
    work: Path,
    typekin: Path,
    case: str,
    opt3: bool,
) -> Path:
    crate = work / case
    if crate.exists():
        shutil.rmtree(crate)
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text(manifest(case, typekin, opt3))
    (crate / "src" / "lib.rs").write_text(
        "#![allow(dead_code)]\n" + CASES[case]()
    )
    return crate


PASSES = ("macro_expand_crate", "coherence_checking")


def check(
    work: Path,
    crate: Path,
) -> tuple[float, ...]:
    """Wall time and the time of each of `PASSES` of one check, in
    seconds."""
    command = [
        "cargo",
        "+nightly",
        "rustc",
        "--profile",
        "check",
        "--offline",
        "--quiet",
        "--manifest-path",
        str(crate / "Cargo.toml"),
        "--target-dir",
        str(work / "target"),
        "--",
        "-Ztime-passes",
    ]
    start = time.perf_counter()
    output = subprocess.run(
        command, check=True, capture_output=True, text=True
    ).stderr
    wall = time.perf_counter() - start
    passes = []
    for name in PASSES:
        found = re.search(rf"time:\s+([0-9.]+);[^\n]*\t{name}\n", output)
        passes.append(float(found.group(1)) if found else float("nan"))
    return (wall, *passes)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--label", default="current")
    parser.add_argument("--typekin", type=Path, default=ROOT)
    parser.add_argument("--opt3", action="store_true")
    parser.add_argument("--cases", nargs="+", default=list(CASES))
    args = parser.parse_args()
    work = ROOT / "target" / "macro_cost_bench" / args.label
    print(
        "| case | `check` s | "
        + " | ".join(f"`{it}` s" for it in PASSES)
        + " |"
    )
    print("| --- " * (len(PASSES) + 2) + "|")
    for case in args.cases:
        crate = write_crate(work, args.typekin.resolve(), case, args.opt3)
        check(work, crate)
        runs = []
        for _ in range(args.runs):
            (crate / "src" / "lib.rs").touch()
            runs.append(check(work, crate))
        best = [min(it[column] for it in runs) for column in range(len(runs[0]))]
        cells = " | ".join(f"{it:.3f}" for it in best)
        print(f"| {case} | {cells} |", flush=True)


if __name__ == "__main__":
    main()
