"""What inlining a function of `typekin_proof::v1::internal::hot` is worth: time and
machine code, against a copy that all callers share. Shared by `xscript/benchmarks/hot_*/inline.py`,
each of which measures one function with the cases in its `inline.rs`.

The crate is measured as it is. Its functions are always inlined, so a wrapper
in `inline.rs` that is never inlined holds such a copy; `--cfg` selects it. A
plain `#[inline]` cannot be measured this way: the compiler sees the wrapper,
not the function. Everything is built in `target/hot_inline/`.
"""

import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "xscript" / "snippets"))

from scratch_crate import environment

WAYS = ("inlined", "called")
# Each run already takes the best of several rounds.
RUNS = 3


def instructions(assembly: str) -> dict[str, int]:
    """The number of instructions of each function."""
    counts: dict[str, int] = {}
    name = None
    for line in assembly.splitlines():
        if it := re.match(r"\t\.type\t(.+),@function$", line):
            name = it[1]
            counts[name] = 0
        elif line.startswith(".Lfunc_end"):
            name = None
        elif name is not None and re.match(r"\t[a-z]", line):
            counts[name] += 1
    return counts


def compile_program(
    source: Path,
    crate: Path,
    level: str,
    toolchain: str,
    *flags: str,
) -> tuple[Path, str]:
    """The executable and the assembly of `source`, built by cargo in the folder
    `crate` with `flags` for `rustc`, against the `typekin-proof` of this checkout."""
    crate.mkdir(parents=True, exist_ok=True)
    (crate / "Cargo.lock").write_bytes((ROOT / "Cargo.lock").read_bytes())
    (crate / "Cargo.toml").write_text(
        '[package]\nname = "bench"\nversion = "0.0.0"\nedition = "2024"\n\n'
        "[workspace]\n\n"
        f'[[bin]]\nname = "bench"\npath = "{source}"\n\n'
        f'[dependencies]\ntypekin-proof = {{ path = "{ROOT / "typekin-proof"}" }}\n\n'
        f"[profile.release]\nopt-level = {level if level.isdigit() else repr(level)}\n"
        "codegen-units = 1\n"
    )
    assembly = crate / "bench.s"
    command = ["cargo", f"+{toolchain}", "rustc", "--release", "--offline", "--quiet"]
    # Its own target directory, whatever the caller's cargo configuration says.
    command += ["--target-dir", str(crate / "target"), "--", f"--emit=link,asm={assembly}", *flags]
    subprocess.run(command, check=True, cwd=crate, env=environment())
    return crate / "target/release/bench", assembly.read_text()


def build(cases: Path, level: str, toolchain: str) -> dict[str, tuple[Path, dict[str, int]]]:
    """For each way, the cases' executable and instruction counts."""
    out = ROOT / "target/hot_inline" / f"{cases.parent.name}-{toolchain}-{level}"
    built = {}
    for way in WAYS:
        executable, assembly = compile_program(
            cases,
            out / way,
            level,
            toolchain,
            f"--cfg={way}",
            f"--check-cfg=cfg({', '.join(WAYS)})",
        )
        counts = instructions(assembly)
        counts["shared"] = sum(
            count
            for name, count in counts.items()
            if "8measured" in name or ("typekin_proof" in name and "3hot" in name)
        )
        built[way] = executable, counts
    return built


def measure(cases: Path, level: str, toolchain: str) -> None:
    built = build(cases, level, toolchain)
    times: dict[str, dict[str, float]] = {}
    symbols = {}
    for _ in range(RUNS):
        for way, (executable, _) in built.items():
            output = subprocess.run([executable], check=True, capture_output=True, text=True).stdout
            for line in output.splitlines():
                label, symbol, nanoseconds = line.split("\t")
                symbols[label] = symbol
                row = times.setdefault(label, {})
                row[way] = min(row.get(way, float("inf")), float(nanoseconds))
    print(f"\n### `opt-level = {level}`\n")
    print("| Case | " + " | ".join(f"ns, `{it}`" for it in built), end=" | ")
    print(" | ".join(f"instructions, `{it}`" for it in built) + " |")
    print("| --- " * (1 + 2 * len(built)) + "|")
    for label, row in times.items():
        cells = [f"{row[it]:.1f}" for it in built]
        cells += [str(counts[symbols[label]]) for _, counts in built.values()]
        print(f"| {label} | " + " | ".join(cells) + " |")
    cells = [""] * len(built) + [str(counts["shared"]) for _, counts in built.values()]
    print("| Shared by all cases | " + " | ".join(cells) + " |")


def main(here: str) -> None:
    """Measure the `inline.rs` beside `here`."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--toolchain", default="stable")
    parser.add_argument("--levels", nargs="+", default=["3", "s"])
    arguments = parser.parse_args()
    for level in arguments.levels:
        measure(Path(here).resolve().with_suffix(".rs"), level, arguments.toolchain)
