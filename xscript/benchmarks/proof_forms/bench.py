#!/usr/bin/env python3
"""Compile time of the value sets that `Within` and `Rescale` proofs read, across
typekin revisions. `README.md` beside this file explains the question, the
cases and the results.

    python3 xscript/benchmarks/proof_forms/bench.py
    python3 xscript/benchmarks/proof_forms/bench.py --revs 20bce4b worktree \
        --cases stepwithin100 steprescale20

`worktree` names this checkout; any other revision is taken with `git archive`
into `target/proof_forms_bench/<revision>/tree`. The first one is the base of
the changes. The crates and the timed check are those of
`xscript/macro_cost_bench.py`; this script adds two cases, and takes one sample
of every revision per run, in a rotating order.
"""

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
WORK = ROOT / "target" / "proof_forms_bench"
sys.path.insert(0, str(ROOT / "xscript"))

import macro_cost_bench as macro_cost  # noqa: E402

WORKTREE = "worktree"
REVISIONS = ("237a7de", "756dd14", "20bce4b")


def step_within(mode: str) -> str:
    """Sources and targets that keep 30 to 49 residue classes modulo 60."""
    source = (
        f"#[typekin::integral({mode}, domain = rem_euclid(60) in ..30)]\n"
        "pub struct Src(u32);\n"
    )
    return source + macro_cost.repeat(
        100,
        lambda it: f"#[typekin::integral({mode}, domain = rem_euclid(60) in "
        f"..{30 + it % 20}, friend = _(Src) -> Within)]\n"
        f"pub struct T{it}(u32);\n",
    )


def step_rescale(mode: str) -> str:
    """A source of all 256 residue classes modulo 256: a plain range."""
    source = (
        f"#[typekin::integral({mode}, "
        "domain = (rem_euclid(256) in ..256) & ..=65000)]\n"
        "pub struct Src(u16);\n"
    )
    return source + macro_cost.repeat(
        20,
        lambda it: f"#[typekin::integral({mode}, domain = ..={it + 100}, "
        "friend = _(Src) -> Rescale)]\n"
        f"pub struct R{it}(u32);\n",
    )


macro_cost.CASES["stepwithin100"] = step_within
macro_cost.CASES["steprescale20"] = step_rescale
CASES = (
    "u32v100",
    "within100",
    "mul60",
    "lens60",
    "intervals200",
    "closure20prove",
    "stepwithin100",
    "steprescale20",
)


def tree(revision: str) -> Path:
    if revision == WORKTREE:
        return ROOT
    path = WORK / revision / "tree"
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True)
    with tempfile.TemporaryFile() as archive:
        subprocess.run(
            ["git", "archive", revision], cwd=ROOT, stdout=archive, check=True
        )
        archive.seek(0)
        subprocess.run(["tar", "-x", "-C", str(path)], stdin=archive, check=True)
    return path


def command(revision: str, source: Path) -> list[str]:
    return [
        "cargo",
        f"+{macro_cost.NIGHTLY}",
        "rustc",
        "--profile",
        "check",
        "--offline",
        "--quiet",
        "--manifest-path",
        str(source.parents[1] / "Cargo.toml"),
        "--target-dir",
        str(WORK / revision / "target"),
        "--",
    ]


def expansion_size(command: list[str], env: dict[str, str]) -> int:
    """The bytes of the expanded crate; also builds its dependencies."""
    with tempfile.TemporaryFile() as output:
        subprocess.run(
            [*command, "-Zunpretty=expanded"], stdout=output, env=env, check=True
        )
        return output.tell()


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--revs", nargs="+", default=REVISIONS)
    parser.add_argument("--cases", nargs="+", choices=macro_cost.CASES, default=CASES)
    parser.add_argument("--runs", type=int, default=10)
    args = parser.parse_args()
    if args.runs < 1:
        parser.error("--runs must be positive")

    env = dict(os.environ, CARGO_INCREMENTAL="0")
    version = subprocess.check_output(
        ["rustc", f"+{macro_cost.NIGHTLY}", "-V"], text=True
    ).strip()
    trees = {it: tree(it) for it in args.revs}
    print(f"{version}; incremental off; best of {args.runs}\n")
    print(
        "| case | revision | expansion B | `check` s | change | "
        + " | ".join(f"`{it}` s" for it in macro_cost.PASSES)
        + " |"
    )
    print("| --- " * (len(macro_cost.PASSES) + 5) + "|", flush=True)

    for case in args.cases:
        commands, sources, sizes, samples = {}, {}, {}, {}
        for revision, path in trees.items():
            crate = macro_cost.write_crate(
                WORK / revision, path, case, opt3=False, facet=False
            )
            sources[revision] = crate / "src" / "lib.rs"
            commands[revision] = command(revision, sources[revision])
            sizes[revision] = expansion_size(commands[revision], env)
            samples[revision] = []
        order = list(trees)
        for _ in range(args.runs):
            for revision in order:
                sources[revision].touch()
                samples[revision].append(macro_cost.check(commands[revision], env))
            order.append(order.pop(0))

        base = min(it[0] for it in samples[args.revs[0]])
        for revision, taken in samples.items():
            wall, *passes = (min(column) for column in zip(*taken))
            cells = " | ".join(f"{it:.3f}" for it in passes)
            print(
                f"| {case} | {revision} | {sizes[revision]} | {wall:.3f} | "
                f"{wall / base - 1:+.1%} | {cells} |",
                flush=True,
            )


if __name__ == "__main__":
    main()
