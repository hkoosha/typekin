#!/usr/bin/env python3
"""The ADR 0004 and ADR 0005 measurement: the instructions of the float
`min`, `max`, `clamp`, and `signum` forwards and the integer `signum`
forward, where the domain makes them closed (`Structural::Select`,
`Structural::Signum`).

It writes a library crate of probes, each a `#[no_mangle]` function calling
one forward, under `target/select_asm/<label>/`, against the typekin at
`--typekin` (default: this repository), builds it with `cargo +nightly rustc
--release` (`codegen-units = 1`, function merging off so each probe keeps its
own body) for the host, and prints each probe's instruction count: the lines
of its body in the emitted Intel-syntax assembly that are not labels,
directives, or comments, the cold panic path included. Run it once on the
commit before the change and once on the change, with distinct labels, and
compare the two tables:

    git archive <before> | tar -x -C /tmp/typekin-before
    python3 xscript/asm/select_asm/count.py --label before \
        --typekin /tmp/typekin-before
    python3 xscript/asm/select_asm/count.py --label after

The scratch crate's dependencies come from the measured typekin's
`Cargo.lock`, offline.
"""

import argparse
import re
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]

TYPES = """
#[typekin::ieee_float(domain = 0.0..=1.0, without = ord)]
pub struct Share(f64);

#[typekin::ieee_float(domain = !{0.5})]
pub struct NotHalf(f64);

#[typekin::ieee_float(domain = -1.0..=1.0)]
pub struct Tilt(f64);

#[typekin::integral(domain = -1..=1)]
pub struct Sign(i32);
"""

# Probe name, parameters, and body.
PROBES = [
    ("share_min", "a: Share, b: Share", "Share", "a.min(b)"),
    ("share_max", "a: Share, b: Share", "Share", "a.max(b)"),
    (
        "share_clamp",
        "a: Share, lo: Share, hi: Share",
        "Share",
        "a.clamp(lo, hi)",
    ),
    ("not_half_min", "a: NotHalf, b: NotHalf", "NotHalf", "a.min(b)"),
    ("tilt_signum", "a: Tilt", "Tilt", "a.signum()"),
    ("sign_signum", "a: Sign", "Sign", "a.signum()"),
]


def source() -> str:
    probes = "\n".join(
        f"#[unsafe(no_mangle)]\npub fn {name}({params}) -> {ret} {{\n"
        f"    return {body};\n}}\n"
        for name, params, ret, body in PROBES
    )
    return TYPES + "\n" + probes


def write_crate(
    work: Path,
    typekin: Path,
) -> Path:
    crate = work / "probes"
    if crate.exists():
        shutil.rmtree(crate)
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text(
        f"""[package]
name = "select_asm"
version = "0.0.0"
edition = "2024"
publish = false

[lib]
crate-type = ["rlib"]

[dependencies]
typekin = {{ path = "{typekin / "typekin"}" }}

[profile.release]
codegen-units = 1

[workspace]
"""
    )
    shutil.copy(typekin / "Cargo.lock", crate / "Cargo.lock")
    (crate / "src" / "lib.rs").write_text(source())
    return crate


def build(
    work: Path,
    crate: Path,
) -> Path:
    target = work / "target"
    subprocess.run(
        [
            "cargo",
            "+nightly",
            "rustc",
            "--release",
            "--lib",
            "--offline",
            "--quiet",
            "--manifest-path",
            str(crate / "Cargo.toml"),
            "--target-dir",
            str(target),
            "--",
            "--emit",
            "asm",
            "-C",
            "llvm-args=-x86-asm-syntax=intel",
            "-Z",
            "merge-functions=disabled",
        ],
        check=True,
    )
    found = sorted(
        target.glob("**/select_asm-*.s"), key=lambda it: it.stat().st_mtime
    )
    if not found:
        raise RuntimeError(f"no assembly under {target}")
    return found[-1]


def instructions(
    assembly: str,
    name: str,
) -> int:
    body = re.search(
        rf"^{name}:\n(.*?)^\.Lfunc_end", assembly, re.MULTILINE | re.DOTALL
    )
    if body is None:
        raise RuntimeError(f"no probe {name}")
    return sum(
        1
        for line in body.group(1).splitlines()
        if line.strip()
        and not line.strip().startswith((".", "#"))
        and not line.strip().endswith(":")
    )


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--label", default="current")
    parser.add_argument("--typekin", type=Path, default=ROOT)
    args = parser.parse_args()
    work = ROOT / "target" / "select_asm" / args.label
    crate = write_crate(work, args.typekin.resolve())
    assembly = build(work, crate).read_text()
    print("| probe | instructions |")
    print("| --- | --- |")
    for name, *_ in PROBES:
        print(f"| `{name}` | {instructions(assembly, name)} |")


if __name__ == "__main__":
    main()
