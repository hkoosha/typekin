#!/usr/bin/env python3
"""Runtime of `typekin_proof::v1::internal::hot::same` against other ways to compare a
text with a fixed one. `README.md` beside this file explains the question and
the results.

    python3 xscript/benchmarks/hot_same/bench.py
    python3 xscript/benchmarks/hot_same/bench.py --toolchain nightly --levels 2
    python3 xscript/benchmarks/hot_same/bench.py --asm same_16 early_exit_16

It builds `bench.rs` against the `typekin-proof` of this checkout with cargo,
under `target/hot_same/`. `--asm` prints the machine code of the named
functions instead of timing them.
"""

import argparse
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE.parent))

from hot_inline import compile_program

WORK = ROOT / "target" / "hot_same"
VARIANTS = ("early_exit", "same", "bytes", "eq")
LISTS = {"5 short texts": "short", "2 long texts": "long"}


def build(toolchain: str, level: str) -> tuple[Path, str]:
    """The benchmark's executable and its assembly."""
    return compile_program(HERE / "bench.rs", WORK / f"{toolchain}-{level}", level, toolchain)


def body(assembly: str, symbol: str) -> list[str]:
    """The instructions and labels of `symbol`, without directives."""
    match = re.search(rf"^{symbol}:\n(.*?)^\.Lfunc_end", assembly, re.M | re.S)
    if match is None:
        raise SystemExit(f"no function `{symbol}` in the assembly")
    lines = [line.split("#")[0].rstrip() for line in match[1].splitlines()]
    return [it for it in lines if it and not re.match(r"\s*\.\w+(\s|$)", it)]


def instructions(assembly: str, symbol: str) -> int:
    return sum(line.startswith("\t") for line in body(assembly, symbol))


def table(header: str, rows: dict[str, list[str]]) -> None:
    print(f"\n| {header} | " + " | ".join(f"`{it}`" for it in VARIANTS) + " |")
    print("| --- " * (len(VARIANTS) + 1) + "|")
    for name, cells in rows.items():
        print(f"| {name} | " + " | ".join(cells) + " |")


def run(toolchain: str, level: str) -> None:
    executable, assembly = build(toolchain, level)
    print(f"\n## opt-level {level}")
    counts = {
        name: [str(instructions(assembly, f"{it}_{v}")) for v in VARIANTS]
        for name, it in LISTS.items()
    }
    table("Instructions", counts)

    result = subprocess.run(
        [executable], check=True, capture_output=True, text=True
    )
    groups: dict[str, dict[str, list[str]]] = {}
    for line in result.stdout.splitlines():
        group, name, _, nanoseconds = line.split("\t")
        cells = groups.setdefault(group, {}).setdefault(name, [])
        cells.append(f"{float(nanoseconds):.1f}")
    for group, rows in groups.items():
        table(f"ns, {group}", rows)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--toolchain", default="stable")
    parser.add_argument("--levels", nargs="+", default=["3", "s"])
    parser.add_argument("--asm", nargs="+", metavar="FUNCTION")
    arguments = parser.parse_args()
    for level in arguments.levels:
        if arguments.asm is None:
            run(arguments.toolchain, level)
            continue
        _, assembly = build(arguments.toolchain, level)
        for symbol in arguments.asm:
            print(f"\n{symbol}, opt-level {level}:")
            print("\n".join(body(assembly, symbol)))


if __name__ == "__main__":
    main()
