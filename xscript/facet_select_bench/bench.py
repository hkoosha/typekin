#!/usr/bin/env python3
"""ADR 0038's compiler cost of how a wrapper opts into the facet crate's default
traits: one associated-type selection per family (`TypekinMath<Token>`,
`TypekinCore`), one empty impl per trait, or one marker trait per common
selection.

The archived sources and patches use the names from that revision.
Each variant is a typekin tree: `git archive --base` (default `debe54b`, the
commit that introduced the selections) under
`target/facet_select_bench/<variant>/tree`, with the variant's patch from this
directory applied and the facet crate regenerated as `just facet-gen` does:

- `current`: the tree as it is, `impl TypekinMath<Token> for W { type
  Operations = DefaultIntegerOps; }` and `impl TypekinCore for W { … }`;
- `unbundled` (`unbundled.patch`): the emitter before the selections, one
  empty impl per facet trait (`impl Unary<Token> for W {}`,
  `impl CheckedAdd<Token> for W {}`, `impl CoreBits for W {}`, …);
- `markers` (`markers.patch`): `TypekinCore` as in `current`, and one marker
  trait per common operator selection (`TypekinMathDefaultIntegerOps`, …),
  each with its own token tag, `TypekinMath{Name}Token<Base>`: blanket impls
  keyed on two marker traits overlap (E0119), so a marker's impls are made
  disjoint by the token type. Other selections keep one impl per trait.

Workloads, one library crate each with N wrappers and one function per
wrapper that calls its facet methods:

- `default`: N `integral(with = rt)` over `u32`;
- `mixed`: cycles `integral` `u32`, `integral` `i32`, a validated `f64`
  `float(math = std)`, and a `wrapping` `u16`.

For each variant, workload and N it measures, after a warm-up build:

- `facet`: `typekin-rt` checked once its `lib.rs` is touched;
- `check`: the workload's `cargo check`;
- `release`: the workload's `cargo build --release`.

Every number is rustc's own process: cargo runs this script as its
`RUSTC_WRAPPER`, which runs rustc under `wait4` and logs its wall time, CPU
time (user and system) and peak resident set size, so cargo and the other
crates are not counted. Each run builds every variant in a rotating order;
the table holds medians, and each change is the median over runs of the
ratio to `current` in the same run. `--cpu` pins rustc to one core.

    python3 xscript/facet_select_bench/bench.py 16 128 --runs 6 --cpu 10

The expansion columns count typekin's output: bytes and non-blank lines of
`rustc -Zunpretty=expanded` (every variant expands the same other macros).
"""

import argparse
import json
import os
import shutil
import statistics
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
VARIANTS = ("current", "unbundled", "markers")
CRATE = "bench"
FACET = "typekin_rt"
LOG = "FACET_SELECT_BENCH_LOG"
CPU = "FACET_SELECT_BENCH_CPU"

SHAPES = {
    "u32": (
        "integral(with = rt)",
        "u32",
        "let z = (x + y).map(|p| p.rotate_left(1)); "
        "let a = (!z).checked_add(y)?.checked_shr(2)?; "
        "let _ = a.try_into_u8(); "
        "Some(a.count_ones() as u64 + a.midpoint(y).raw() as u64)",
    ),
    "i32": (
        "integral(with = rt)",
        "i32",
        "let z = x.try_map(|p| p.wrapping_add(1)).ok()?; "
        "let a = z.checked_neg()?.checked_mul(y)?; "
        "Some((a >> 1).raw() as u64)",
    ),
    "f64": (
        "float(domain = 0.0..=1.0, math = std, with = rt)",
        "f64",
        "let z = x.checked_add(y)?; Some(z.sqrt().raw().to_bits())",
    ),
    "u16": (
        "wrapping(with = rt)",
        "u16",
        "let a = (x + y).checked_div(y)?; Some((!a).raw() as u64)",
    ),
}

WORKLOADS = {
    "default": ("u32",),
    "mixed": ("u32", "i32", "f64", "u16"),
}


def wrap(argv: list[str]) -> int:
    """`RUSTC_WRAPPER` mode: run rustc (`argv[0]`) and log the measured
    crates."""
    rustc, *args = argv
    crate = args[args.index("--crate-name") + 1] if "--crate-name" in args else ""
    measured = crate in (CRATE, FACET) and not any(
        it.startswith("-Zunpretty") for it in args
    )
    pin = os.environ.get(CPU)
    command = [rustc, *args]
    if measured and pin:
        command = ["taskset", "-c", pin, *command]
    start = time.perf_counter()
    # Cargo's jobserver descriptors pass through to rustc.
    process = subprocess.Popen(command, close_fds=False)
    _, status, usage = os.wait4(process.pid, 0)
    wall = time.perf_counter() - start
    code = os.waitstatus_to_exitcode(status)
    if measured and code == 0 and LOG in os.environ:
        record = {
            "crate": crate,
            "wall": wall,
            "cpu": usage.ru_utime + usage.ru_stime,
            "rss": usage.ru_maxrss * 1024,
        }
        with open(os.environ[LOG], "a") as log:
            log.write(json.dumps(record) + "\n")
    return code


def quiet(
    command: list[str],
    **kwargs,
) -> None:
    """Runs `command`, its output shown only when it fails: cargo replays
    the cached warnings of path dependencies on every build."""
    done = subprocess.run(command, capture_output=True, text=True, **kwargs)
    if done.returncode != 0:
        sys.stderr.write(done.stdout + done.stderr)
        raise subprocess.CalledProcessError(done.returncode, command)


def tree(
    work: Path,
    base: str,
    variant: str,
) -> Path:
    """`base` with `variant`'s patch and a regenerated facet."""
    target = work / variant / "tree"
    if target.exists():
        shutil.rmtree(target)
    target.mkdir(parents=True)
    archive = subprocess.run(
        ["git", "-C", str(ROOT), "archive", base],
        check=True,
        capture_output=True,
    ).stdout
    subprocess.run(["tar", "-x", "-C", str(target)], input=archive, check=True)
    if variant != "current":
        patch = (HERE / f"{variant}.patch").read_bytes()
        subprocess.run(
            ["patch", "-p1", "--quiet", "-d", str(target)],
            input=patch,
            check=True,
        )
    # As `just facet-gen`: the facet crate is a dev-dependency of the test that
    # writes it, so its generated modules are emptied first.
    for module in (target / "typekin-rt" / "src").glob("zz_gen_*.rs"):
        module.write_text("")
    quiet(
        [
            "cargo",
            "+nightly",
            "test",
            "--locked",
            "--offline",
            "--quiet",
            "-p",
            "typekin-macros",
            "--lib",
            "ztests::unit::t_rt_gen",
        ],
        cwd=target,
        env={**os.environ, "TYPEKIN_RT_BLESS": "1"},
    )
    return target


def source(
    workload: str,
    count: int,
) -> str:
    shapes = WORKLOADS[workload]
    items = []
    for index in range(count):
        attribute, raw, body = SHAPES[shapes[index % len(shapes)]]
        items.append(
            f"#[typekin::{attribute}]\n"
            f"pub struct W{index}({raw});\n\n"
            f"#[inline(never)]\n"
            f"pub fn work_{index}(x: W{index}, y: W{index}) -> Option<u64> {{\n"
            f"    {body}\n"
            f"}}\n"
        )
    return (
        "#![allow(dead_code, clippy::needless_return)]\n\n"
        "use typekin::rt::prelude::*;\n\n" + "\n".join(items)
    )


def write_crate(
    work: Path,
    variant: str,
    workload: str,
    count: int,
) -> Path:
    crate = work / variant / f"{workload}_{count}"
    if crate.exists():
        shutil.rmtree(crate)
    (crate / "src").mkdir(parents=True)
    typekin = work / variant / "tree" / "typekin"
    (crate / "Cargo.toml").write_text(
        f"""[package]
name = "{CRATE}"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[lib]
crate-type = ["rlib"]

[dependencies]
typekin = {{ path = "{typekin}", features = ["rt", "rt_std"] }}
"""
    )
    (crate / "src" / "lib.rs").write_text(source(workload, count))
    return crate


class Runner:
    def __init__(
        self,
        work: Path,
        cpu: str | None,
    ) -> None:
        self.work = work
        self.log = work / "rustc.jsonl"
        self.wrapper = work / "rustc-wrapper"
        self.wrapper.write_text(
            f'#!/bin/sh\nexec "{sys.executable}" "{Path(__file__).resolve()}" '
            '--wrap "$@"\n'
        )
        self.wrapper.chmod(0o755)
        self.env = {**os.environ, "RUSTC_WRAPPER": str(self.wrapper), LOG: str(self.log)}
        if cpu is not None:
            self.env[CPU] = cpu

    def cargo(
        self,
        variant: str,
        crate: Path,
        *args: str,
    ) -> list[dict]:
        """The records the wrapper logged for one cargo command."""
        self.log.write_text("")
        quiet(
            [
                "cargo",
                "+nightly",
                *args,
                "--offline",
                "--quiet",
                "--manifest-path",
                str(crate / "Cargo.toml"),
                "--target-dir",
                str(self.work / variant / "target"),
            ],
            env=self.env,
        )
        return [json.loads(it) for it in self.log.read_text().splitlines()]

    def measure(
        self,
        variant: str,
        crate: Path,
        mode: str,
    ) -> dict:
        if mode == "facet":
            touched = self.work / variant / "tree" / "typekin-rt" / "src" / "lib.rs"
            args, crate_name = ("check",), FACET
        else:
            touched = crate / "src" / "lib.rs"
            args = ("check",) if mode == "check" else ("build", "--release")
            crate_name = CRATE
        touched.touch()
        records = self.cargo(variant, crate, *args)
        found = [it for it in records if it["crate"] == crate_name]
        if len(found) != 1:
            raise RuntimeError(f"{variant} {mode}: rustc records {records}")
        return found[0]


def expansion(crate: Path) -> tuple[int, int]:
    output = subprocess.run(
        [
            "cargo",
            "+nightly",
            "rustc",
            "--offline",
            "--quiet",
            "--profile",
            "check",
            "--manifest-path",
            str(crate / "Cargo.toml"),
            "--target-dir",
            str(crate.parent / "expand"),
            "--",
            "-Zunpretty=expanded",
        ],
        check=True,
        capture_output=True,
    ).stdout
    return len(output), sum(1 for it in output.splitlines() if it.strip())


def change(
    runs: list[dict],
    variant: str,
    field: str,
) -> float:
    """The median over runs of `variant`'s ratio to `current`, in percent."""
    ratios = [
        it[variant][field] / it["current"][field] - 1 for it in runs
    ]
    return 100 * statistics.median(ratios)


def report(
    label: str,
    runs: list[dict],
    sizes: dict | None,
) -> None:
    for variant in VARIANTS:
        median = {
            field: statistics.median(it[variant][field] for it in runs)
            for field in ("wall", "cpu", "rss")
        }
        cells = [
            label,
            variant,
            f"{median['wall'] * 1000:.1f}",
            f"{median['cpu'] * 1000:.1f}",
            f"{median['rss'] / 2**20:.1f}",
        ]
        if variant == "current":
            cells += ["", "", ""]
        else:
            cells += [
                f"{change(runs, variant, field):+.2f}"
                for field in ("wall", "cpu", "rss")
            ]
        if sizes is not None:
            cells += [str(it) for it in sizes[variant]]
        else:
            cells += ["", ""]
        print("| " + " | ".join(cells) + " |", flush=True)


def main() -> None:
    if sys.argv[1:2] == ["--wrap"]:
        sys.exit(wrap(sys.argv[2:]))
    parser = argparse.ArgumentParser()
    parser.add_argument("counts", type=int, nargs="+")
    parser.add_argument("--runs", type=int, default=6)
    parser.add_argument("--base", default="debe54b")
    parser.add_argument("--cpu", help="pin rustc to this core (taskset)")
    parser.add_argument("--workloads", nargs="+", default=list(WORKLOADS))
    parser.add_argument(
        "--reuse",
        action="store_true",
        help="keep the variant trees of an earlier run",
    )
    args = parser.parse_args()
    work = ROOT / "target" / "facet_select_bench"
    work.mkdir(parents=True, exist_ok=True)
    stale = [
        variant
        for variant in VARIANTS
        if not (args.reuse and (work / variant / "tree").exists())
    ]
    with ThreadPoolExecutor() as pool:
        list(pool.map(lambda it: tree(work, args.base, it), stale))
    runner = Runner(work, args.cpu)
    cases = [("facet", None)] + [
        (workload, count) for count in args.counts for workload in args.workloads
    ]
    print(
        "| case | variant | wall ms | CPU ms | peak RSS MiB | wall % | CPU % "
        "| RSS % | expansion B | expansion lines |"
    )
    print("| --- " * 10 + "|")
    for workload, count in cases:
        modes = ("facet",) if count is None else ("check", "release")
        crates = {
            variant: write_crate(
                work,
                variant,
                args.workloads[0] if count is None else workload,
                args.counts[0] if count is None else count,
            )
            for variant in VARIANTS
        }
        sizes = None
        if count is not None:
            sizes = {variant: expansion(crates[variant]) for variant in VARIANTS}
        for variant in VARIANTS:
            for mode in modes:
                runner.measure(variant, crates[variant], mode)
        results = {mode: [] for mode in modes}
        for run in range(args.runs):
            order = VARIANTS[run % 3 :] + VARIANTS[: run % 3]
            measured = {mode: {} for mode in modes}
            for variant in order:
                for mode in modes:
                    measured[mode][variant] = runner.measure(
                        variant, crates[variant], mode
                    )
            for mode in modes:
                results[mode].append(measured[mode])
        for mode in modes:
            label = "facet" if count is None else f"{workload} {count} {mode}"
            report(label, results[mode], None if mode == "facet" else sizes)


if __name__ == "__main__":
    main()
