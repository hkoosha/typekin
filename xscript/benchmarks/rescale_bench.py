#!/usr/bin/env python3
"""The ADR 0027 measurement: what one `Rescale` map costs at run time.

It writes one binary crate per build under
`target/rescale_bench/<label>/`, against the typekin at `--typekin` (default:
this repository), with the same source: `safe` without `unsafe`, and `unsafe`
with it in every type, by `TYPEKIN_TEST_FLAGS=unsafe__always_required`. It builds each with
`cargo +nightly build --release` (opt-level 3, one codegen unit), runs it
`--runs` times, and prints the best (least) nanoseconds per call of each probe.
Run it once on the commit before a change and once on the change, with distinct
labels, and compare the two tables:

    git archive <before> | tar -x -C /tmp/typekin-before
    python3 xscript/benchmarks/rescale_bench.py --label before \
        --typekin /tmp/typekin-before
    python3 xscript/benchmarks/rescale_bench.py --label after

Probes, each `rescale` on a `black_box`ed source over its whole hull:
- `narrow`: `Gauge(u8)` (`..=200`) onto `u8` (`..=100`), both spans below
  `2^64`: one `u128` multiplication, stored as a plain `u8`;
- `enum`: the same with the storage that typekin chooses: an enum in the
  `unsafe` crate, and as `narrow` in the `safe` one;
- `wide_target`: `Gauge` onto a `u128` without a domain: a 256-bit
  product divided by a span below `2^64`;
- `wide_source`: a `u128` source onto `u8`: a span of `2^128 - 1`;
- `u64_source`: a `u64` onto a `u128`: both spans of 64 bits or more.
"""

import argparse
import os
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CALLS = 20_000_000

SOURCE = """#![allow(dead_code, clippy::needless_return)]

use std::hint::black_box;
use std::time::Instant;

#[typekin::integral(domain = ..=200)]
pub struct Gauge(u8);

#[typekin::integral(
    domain = ..=100,
    overlay = plain_storage,
    friend = Rescale for Gauge,
)]
pub struct Narrow(u8);

#[typekin::integral(domain = ..=100, friend = Rescale for Gauge)]
pub struct Stored(u8);

#[typekin::integral(friend = Rescale for Gauge)]
pub struct WideTarget(u128);

#[typekin::integral(friend = Rescale for u128)]
pub struct WideSource(u8);

#[typekin::integral(friend = Rescale for u64)]
pub struct U64Source(u128);

/// Nanoseconds per call of `probe` over `calls` inputs.
fn time(calls: u64, probe: impl Fn(u64) -> u128) -> f64 {
    let start = Instant::now();
    let mut total = 0u128;
    for index in 0..calls {
        total = total.wrapping_add(probe(black_box(index)));
    }
    black_box(total);
    return start.elapsed().as_nanos() as f64 / calls as f64;
}

fn gauge(index: u64) -> Gauge {
    return Gauge::make_clamped((index % 201) as u8);
}

fn main() {
    let calls = CALLS;
    let probes: [(&str, &dyn Fn(u64) -> u128); 5] = [
        ("narrow", &|it| Narrow::rescale(gauge(it)).raw().into()),
        ("enum", &|it| Stored::rescale(gauge(it)).raw().into()),
        ("wide_target", &|it| WideTarget::rescale(gauge(it)).raw()),
        ("wide_source", &|it| {
            let value = u128::from(it).wrapping_mul(0x9e37_79b9_7f4a_7c15_f39c_c060_5ced_c835);
            return WideSource::rescale(value).raw().into();
        }),
        ("u64_source", &|it| {
            U64Source::rescale(it.wrapping_mul(0x9e37_79b9_7f4a_7c15)).raw()
        }),
    ];
    for (name, probe) in probes {
        println!("{name} {:.3}", time(calls, probe));
    }
}
"""


# `TYPEKIN_TEST_FLAGS` of each build. No type of `SOURCE` has the `unsafe` overlay.
BUILDS = {"safe": "", "unsafe": "unsafe__always_required"}


def manifest(typekin: Path) -> str:
    return f"""[package]
name = "rescale_bench"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
typekin = {{ path = "{typekin / 'typekin'}" }}

[profile.release]
opt-level = 3
codegen-units = 1
"""


def measure(
    work: Path,
    typekin: Path,
    build: str,
    runs: int,
) -> dict[str, float]:
    """The best nanoseconds per call of each probe of one crate."""
    crate = work / build
    if crate.exists():
        shutil.rmtree(crate)
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text(manifest(typekin))
    (crate / "src" / "main.rs").write_text(
        SOURCE.replace("CALLS", f"{CALLS}u64", 1)
    )
    command = ["cargo", "+nightly", "build", "--release", "--offline"]
    env = dict(os.environ, TYPEKIN_UNSAFE="", TYPEKIN_TEST_FLAGS=BUILDS[build])
    subprocess.run([*command, "--quiet"], check=True, cwd=crate, env=env)
    binary = crate / "target" / "release" / "rescale_bench"
    best: dict[str, float] = {}
    for _ in range(runs):
        output = subprocess.run(
            [str(binary)], check=True, capture_output=True, text=True
        ).stdout
        for line in output.splitlines():
            name, value = line.split()
            best[name] = min(best.get(name, float("inf")), float(value))
    return best


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--label", default="current")
    parser.add_argument("--typekin", type=Path, default=ROOT)
    args = parser.parse_args()
    work = ROOT / "target" / "rescale_bench" / args.label
    typekin = args.typekin.resolve()
    best = {it: measure(work, typekin, it, args.runs) for it in BUILDS}
    print(f"ns per call, {args.label}, best of {args.runs}:\n")
    print("| probe | " + " | ".join(BUILDS) + " |")
    print("| --- " * (1 + len(BUILDS)) + "|")
    for name in best["safe"]:
        cells = " | ".join(f"{best[it][name]:.2f}" for it in BUILDS)
        print(f"| {name} | {cells} |")


if __name__ == "__main__":
    main()
