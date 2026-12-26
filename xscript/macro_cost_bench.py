#!/usr/bin/env python3
"""Consumer compile time of typekin declarations: the harness behind the
macro-cost evidence of ADR 0003 (shared per-width analysis, memoized
forms), ADR 0004 (float extremes), ADR 0020 (friend slots without a friend),
ADR 0038 (the engines' inline source), ADR 0041 (gate M), and the
`build-override` tip of `typekin/src/lib.rs`.

    python3 xscript/macro_cost_bench.py --gate --runs 3

Gate M compares explicit `without = external` and `with = external` consumers for the
seven standard cases and `within100`. Otherwise run inline cases only.
`--cases` overrides the case list in either mode.

For each case it writes a library crate under `target/macro_cost_bench/<label>/`
against the typekin at `--typekin` (default: this repository). One untimed
`cargo +nightly rustc --profile check -- -Zunpretty=expanded` both warms the
shared dependencies and measures the full expanded crate in bytes. Then it
touches `lib.rs` for each `--runs` check with `-Ztime-passes` and incremental
compilation off. It prints the best per column: wall time, `macro_expand_crate`
and `coherence_checking`. For a before/after comparison use distinct labels:

    git archive <before> | tar -x -C /tmp/typekin-before
    python3 xscript/macro_cost_bench.py --label before \
        --typekin /tmp/typekin-before
    python3 xscript/macro_cost_bench.py --label after

`--opt3` adds `[profile.dev.build-override] opt-level = 3` to each crate,
which builds the proc macro optimized; compare it with a run without.

Cases (u32 unless noted):
- `bitflag200`: 200 `#[typekin::bitflag(repr = u8)]` enums of three
  variants;
- `u32v100`: 100 `integral(domain = 1..=N)`;
- `sat100`: 100 `integral(overlay = saturating, domain = 1..=N)`, whose
  primitive is no `Math` friend;
- `range60`: 60 `integral(domain = 1..=N)`;
- `lens60`: 60 `integral` with a lens union,
  `(rem_euclid(1000) in ..=K) | (abs_diff(500000) in ..=3)`;
- `within100`: one `Src(u8)` and 100 targets `u16` with
  `friend = Within for Src`;
- `roster2000`, `roster8000`: one `integral` whose domain is a set of 2000
  or 8000 distinct values;
- `float4800`: one `f64` `ieee_float` whose domain is a union of 4800 intervals.

The shapes of the binding release (`zmachinery::quote`), 100 each:
- `int100`: `integral` without a domain;
- `float100`: `f64` `float(domain = 0.0..=N)`;
- `bitflag100`: `bitflag(repr = u8)` enums of three variants;
- `text100`: `String` `text` with `len` and `chars` constraints;
- `friend100`: `integral(domain = 1..=N)` with a `Make` friend of a caller
  type (`Imports::Block`, its scope split around the friend's items);
- `hole100`: `integral(domain = (1..=N) & !{3})`, whose validation writes
  `__value != 3`, a binding before a `!` that names no macro.

The closure-proof shapes of ADR 0005:
- `mul60`: 60 `integral(domain = mul(3) & ..=N)`, whose operations the
  congruence rules decide;
- `intervals200`: 10 `integral` whose domains are unions of 200 intervals,
  over the proof's work budget, so its operands are widened;
- `closure20`, `closure20prove`: the same 10 signed multiples-of-four and
  10 mask sets with the same proof budget, without and with explicit
  symbolic proofs. Compare with `intervals200` for heavy widening:

    python3 xscript/macro_cost_bench.py --cases closure20 closure20prove intervals200

- `enum20`, `enum20prove`: 20 `u8` `integral(domain = self::is_even(_))` with a
  `const fn` callback, without and with `prove = [add, sub, mul, bitand,
  bitor, bitxor, shl]`, which rustc proves by enumeration.
"""

import argparse
import os
import random
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
WORK = ROOT / "target" / "macro_cost_bench"
NIGHTLY = os.environ.get("TYPEKIN_NIGHTLY", "nightly")
GATE_CASES = (
    "u32v100", "int100", "float100", "bitflag100", "text100", "friend100", "hole100",
    "within100",
)


def mode(facet: bool) -> str:
    return "with = external" if facet else "without = external"


def dependency(typekin: Path, facet: bool, *extra: str) -> str:
    features = ", ".join(f'"{it}"' for it in ("facet", *extra)) if facet else ""
    return (
        f'typekin = {{ path = "{typekin / "typekin"}", default-features = false, '
        f'features = [{features}] }}'
    )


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


def closure_cases(mode: str, prove: bool) -> str:
    def item(index: int) -> str:
        if index % 2:
            # A full signed progression crosses zero. Wrapping arithmetic
            # preserves the low zero bits, including for checked results.
            raw, domain, ops = "i32", "mul(4)", "add, sub, mul"
        else:
            # Pairwise AND and OR select one of the two masks. All 16
            # parts fit at MAX_WORK; the default budget would merge them.
            raw = "u32"
            domain = "{" + ", ".join(str((1 << k) - 1) for k in range(16)) + "}"
            ops = "bitand, bitor"
        budget = f"prove = [{ops}]" if prove else "with = max_proof_budget"
        return (
            f"#[typekin::integral({mode}, domain = {domain}, {budget})]\n"
            f"pub struct C{index}({raw});\n"
        )

    return repeat(20, item)


CASES = {
    "bitflag200": lambda mode: repeat(
        200,
        lambda it: f"#[typekin::bitflag({mode}, repr = u8)]\n"
        f"pub enum F{it} {{ A = 1, B = 2, C = 4 }}\n",
    ),
    "u32v100": lambda mode: repeat(
        100,
        lambda it: f"#[typekin::integral({mode}, domain = 1..={it + 2})]\n"
        f"pub struct W{it}(u32);\n",
    ),
    "sat100": lambda mode: repeat(
        100,
        lambda it: f"#[typekin::integral({mode}, overlay = saturating, domain = 1..={it + 2})]\n"
        f"pub struct S{it}(u32);\n",
    ),
    "range60": lambda mode: repeat(
        60,
        lambda it: f"#[typekin::integral({mode}, domain = 1..={it + 2})]\n"
        f"pub struct R{it}(u32);\n",
    ),
    "lens60": lambda mode: repeat(
        60,
        lambda it: f"#[typekin::integral({mode}, domain = (rem_euclid(1000) in "
        f"..={it % 10 + 1}) | (abs_diff(500000) in ..=3))]\n"
        f"pub struct L{it}(u32);\n",
    ),
    "within100": lambda mode: f"#[typekin::integral({mode}, domain = ..=100)]\n"
    "pub struct Src(u8);\n"
    + repeat(
        100,
        lambda it: f"#[typekin::integral({mode}, domain = ..={it + 200}, "
        "friend = Within for Src)]\n"
        f"pub struct T{it}(u16);\n",
    ),
    "roster2000": lambda mode: f"#[typekin::integral({mode}, domain = {roster(2000)})]\n"
    "pub struct Ro(u32);\n",
    "roster8000": lambda mode: f"#[typekin::integral({mode}, domain = {roster(8000)})]\n"
    "pub struct Ro(u32);\n",
    "float4800": lambda mode: f"#[typekin::ieee_float({mode}, domain = "
    f"{float_union(4800)})]\npub struct Fl(f64);\n",
    "int100": lambda mode: repeat(
        100,
        lambda it: f"#[typekin::integral({mode})]\npub struct I{it}(u32);\n",
    ),
    "float100": lambda mode: repeat(
        100,
        lambda it: f"#[typekin::ieee_float({mode}, domain = 0.0..={it + 2}.0)]\n"
        f"pub struct F{it}(f64);\n",
    ),
    "bitflag100": lambda mode: repeat(
        100,
        lambda it: f"#[typekin::bitflag({mode}, repr = u8)]\n"
        f"pub enum B{it} {{ A = 1, B = 2, C = 4 }}\n",
    ),
    "text100": lambda mode: repeat(
        100,
        lambda it: f"#[typekin::text({mode}, len = 1..={it + 2}, "
        "chars = ascii_alphanumeric)]\n"
        f"pub struct T{it}(String);\n",
    ),
    "friend100": lambda mode: "pub struct Src(pub u32);\n"
    "impl From<Src> for u32 { fn from(it: Src) -> u32 { it.0 } }\n"
    + repeat(
        100,
        lambda it: f"#[typekin::integral({mode}, domain = 1..={it + 2}, "
        "friend = Make for Src)]\n"
        f"pub struct G{it}(u32);\n",
    ),
    "hole100": lambda mode: repeat(
        100,
        lambda it: f"#[typekin::integral({mode}, domain = (1..={it + 5}) & !{{3}})]\n"
        f"pub struct H{it}(u32);\n",
    ),
    "mul60": lambda mode: repeat(
        60,
        lambda it: f"#[typekin::integral({mode}, domain = mul(3) & ..={3 * it + 30})]\n"
        f"pub struct M{it}(u32);\n",
    ),
    "intervals200": lambda mode: repeat(
        10,
        lambda it: f"#[typekin::integral({mode}, domain = "
        + " | ".join(f"{10 * k + it}..={10 * k + it + 4}" for k in range(200))
        + f")]\npub struct V{it}(u32);\n",
    ),
    "closure20": lambda mode: closure_cases(mode, False),
    "closure20prove": lambda mode: closure_cases(mode, True),
    "enum20": lambda mode: ENUM_CALLBACK
    + repeat(
        20,
        lambda it: f"#[typekin::integral({mode}, domain = self::is_even(_))]\n"
        f"pub struct E{it}(u8);\n",
    ),
    "enum20prove": lambda mode: ENUM_CALLBACK
    + repeat(
        20,
        lambda it: f"#[typekin::integral({mode}, domain = self::is_even(_), prove = [add, sub, "
        "mul, bitand, bitor, bitxor, shl])]\n"
        f"pub struct E{it}(u8);\n",
    ),
}

ENUM_CALLBACK = "pub const fn is_even(value: u8) -> bool { value % 2 == 0 }\n"


def manifest(
    name: str,
    dependency_line: str,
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
{dependency_line}
{profile}"""


def write_crate(
    work: Path,
    typekin: Path,
    case: str,
    opt3: bool,
    facet: bool,
) -> Path:
    name = f"{case}_{'facet' if facet else 'inline'}"
    crate = work / name
    if crate.exists():
        shutil.rmtree(crate)
    (crate / "src").mkdir(parents=True)
    extra = ("facet_alloc",) if case == "text100" else ()
    (crate / "Cargo.toml").write_text(manifest(name, dependency(typekin, facet, *extra), opt3))
    shutil.copy(typekin / "Cargo.lock", crate / "Cargo.lock")
    (crate / "src" / "lib.rs").write_text("#![allow(dead_code)]\n" + CASES[case](mode(facet)))
    return crate


PASSES = ("macro_expand_crate", "coherence_checking")


def check(command: list[str], env: dict[str, str]) -> tuple[float, ...]:
    """The wall and pass times of a single consumer check, in seconds."""
    start = time.perf_counter()
    result = subprocess.run(
        [*command, "-Ztime-passes"], stderr=subprocess.PIPE, text=True, env=env
    )
    wall = time.perf_counter() - start
    if result.returncode:
        sys.stderr.write(result.stderr)
        result.check_returncode()
    passes = []
    for name in PASSES:
        found = re.search(rf"^time:\s+([0-9.]+);.*\s{name}$", result.stderr, re.MULTILINE)
        if not found:
            raise RuntimeError(f"no {name} timing in rustc output:\n{result.stderr}")
        passes.append(float(found.group(1)))
    return (wall, *passes)


def report(target: Path, cases, runs: int) -> None:
    """Measure (label, facet, source file) cases, sharing the Cargo dependency cache."""
    env = dict(os.environ, CARGO_INCREMENTAL="0")
    version = subprocess.check_output(["rustc", f"+{NIGHTLY}", "-V"], text=True).strip()
    print(f"{version}; incremental off; best of {runs}; rustc -Zunpretty=expanded\n")
    print(
        "| case | variant | expansion B | `check` s | "
        + " | ".join(f"`{it}` s" for it in PASSES)
        + " |"
    )
    print("| --- " * (len(PASSES) + 4) + "|", flush=True)
    for label, facet, source in cases:
        command = [
            "cargo",
            f"+{NIGHTLY}",
            "rustc",
            "--profile",
            "check",
            "--offline",
            "--quiet",
            "--manifest-path",
            str(source.parents[1] / "Cargo.toml"),
            "--target-dir",
            str(target),
            "--",
        ]
        # Warm dependencies without a separate throwaway check. Count the bytes
        # without retaining the expanded crate in Python or timing the printer.
        with tempfile.TemporaryFile() as output:
            subprocess.run([*command, "-Zunpretty=expanded"], stdout=output, env=env, check=True)
            size = output.tell()
        if not size:
            raise RuntimeError(f"no expansion for {source}")
        samples = []
        for _ in range(runs):
            source.touch()
            samples.append(check(command, env))
        cells = " | ".join(f"{min(column):.3f}" for column in zip(*samples))
        variant = "facet" if facet else "inline"
        print(f"| {label} | {variant} | {size} | {cells} |", flush=True)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--label", default="current")
    parser.add_argument("--typekin", type=Path, default=ROOT)
    parser.add_argument("--opt3", action="store_true")
    parser.add_argument("--cases", nargs="+", choices=CASES)
    parser.add_argument("--gate", action="store_true", help="compare inline and facet for ADR 0041")
    args = parser.parse_args()
    if args.runs < 1:
        parser.error("--runs must be positive")
    work = WORK / args.label
    typekin = args.typekin.resolve()
    cases = args.cases or (GATE_CASES if args.gate else CASES)
    sources = (
        (case, facet, write_crate(work, typekin, case, args.opt3, facet) / "src" / "lib.rs")
        for case in cases
        for facet in ((False, True) if args.gate else (False,))
    )
    report(work / "target", sources, args.runs)


if __name__ == "__main__":
    main()
