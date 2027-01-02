#!/usr/bin/env python3
"""`hot::rescale`, which calculates in the exact integer types, against the same
calculation in `u128`. `README.md` beside this file explains the question and the
results.

    python3 xscript/benchmarks/hot_map_exact/bench.py
    python3 xscript/benchmarks/hot_map_exact/bench.py --toolchain nightly --levels 2

It builds `bench.rs` against the typekin of this checkout with cargo's release
profile, under `target/hot_map_exact/`: once with `unsafe` in every type, by
`TYPEKIN_TEST_FLAGS=unsafe__always_required`, and once without it.
"""

import argparse
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(ROOT / "xscript" / "snippets"))

from hot_inline import instructions
from scratch_crate import environment

WORK = ROOT / "target" / "hot_map_exact"
# Each run already takes the best of several rounds.
RUNS = 3
# The columns: the build (the features of `bench.rs`) and the variant in it.
VARIANTS = {
    ("trusted", "friend_u128"): "`unsafe`: `u128`",
    ("trusted", "friend_exact"): "`unsafe`: exact",
    ("", "friend_u128"): "safe: `u128`",
    ("", "friend_exact"): "safe: exact",
    ("", "unknown_u128"): "unknown: `u128`",
    ("", "unknown_exact"): "unknown: exact",
}
# `TYPEKIN_TEST_FLAGS` of each build. No type of `bench.rs` has the `unsafe` overlay.
BUILDS = {"trusted": "unsafe__always_required", "": ""}
Variant = tuple[str, str]
MODES = {
    "call": "ns per call",
    "chain": "ns per call, each waiting for the one before",
    "slice": "ns per number of a slice",
}


def build(toolchain: str, level: str, features: str) -> tuple[Path, str]:
    """The benchmark's executable and its assembly."""
    crate = WORK / f"{toolchain}-{level}-{features or 'safe'}"
    crate.mkdir(parents=True, exist_ok=True)
    (crate / "Cargo.lock").write_bytes((ROOT / "Cargo.lock").read_bytes())
    (crate / "Cargo.toml").write_text(
        '[package]\nname = "bench"\nversion = "0.0.0"\nedition = "2024"\n\n'
        "[workspace]\n\n"
        f'[[bin]]\nname = "bench"\npath = "{HERE / "bench.rs"}"\n\n'
        "[features]\ntrusted = []\n\n"
        f'[dependencies]\ntypekin = {{ path = "{ROOT / "typekin"}" }}\n\n'
        f"[profile.release]\nopt-level = {level if level.isdigit() else repr(level)}\n"
        "codegen-units = 1\n"
    )
    assembly = crate / "bench.s"
    command = ["cargo", f"+{toolchain}", "rustc", "--release", "--offline", "--quiet"]
    # Its own target directory, whatever the caller's cargo configuration says.
    command += ["--features", features, "--target-dir", str(crate / "target"), "--", f"--emit=link,asm={assembly}"]
    command += ["-Csymbol-mangling-version=v0"]
    env = environment() | {"TYPEKIN_UNSAFE": "", "TYPEKIN_TEST_FLAGS": BUILDS[features]}
    subprocess.run(command, check=True, cwd=crate, env=env)
    return crate / "target/release/bench", assembly.read_text()


def counts(
    assemblies: dict[str, str],
    cases: list[str],
) -> dict[str, dict[Variant, str]]:
    """The number of instructions of each `call`, by case and variant. `=` if
    LLVM removed it, because another one has the same machine code."""
    found = {it: instructions(text) for it, text in assemblies.items()}

    def count(case: str, variant: Variant) -> str:
        features, name = variant
        module = f"timed_{name}"
        end = f"{len(case)}{case}{len(module)}{module}4call"
        symbols = found[features].items()
        return next((str(it) for symbol, it in symbols if symbol.endswith(end)), "=")

    return {case: {it: count(case, it) for it in VARIANTS} for case in cases}


def table(title: str, rows: dict[str, dict[Variant, str]]) -> None:
    print(f"\n{title}:\n")
    print("| Case | " + " | ".join(VARIANTS.values()) + " |")
    print("| --- " * (1 + len(VARIANTS)) + "|")
    for case, cells in rows.items():
        name = case.replace("_to_", "` to `")
        print(f"| `{name}` | " + " | ".join(cells[it] for it in VARIANTS) + " |")


def measure(toolchain: str, level: str) -> None:
    built = {it: build(toolchain, level, it) for it in BUILDS}
    best: dict[tuple[str, str, Variant], float] = {}
    for _ in range(RUNS):
        for features, (executable, _) in built.items():
            output = subprocess.run(
                [executable], check=True, capture_output=True, text=True
            ).stdout
            for line in output.splitlines():
                mode, case, variant, nanoseconds = line.split("\t")
                key = mode, case, (features, variant)
                best[key] = min(best.get(key, float("inf")), float(nanoseconds))
    print(f"\n### `opt-level = {level}`")
    cases = list(dict.fromkeys(case for _, case, _ in best))
    for mode, title in MODES.items():
        table(title, {it: {v: f"{best[mode, it, v]:.1f}" for v in VARIANTS} for it in cases})
    table("Instructions per call", counts({it: text for it, (_, text) in built.items()}, cases))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--toolchain", default="stable")
    parser.add_argument("--levels", nargs="+", default=["3", "s"])
    arguments = parser.parse_args()
    for level in arguments.levels:
        measure(arguments.toolchain, level)


if __name__ == "__main__":
    main()
