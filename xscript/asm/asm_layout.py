#!/usr/bin/env python3
"""ADR 0040's batching check: the assembly fixture crate built batched (one
crate per target, opt-level and mode, one module per case) against each case built
alone, compared probe by probe after the same normalization the assembly
tests use.

Run it when an `asm_case_*.rs` is added or the nightly toolchain moves, from
the repository root: `python3 xscript/asm/asm_layout.py`.

It runs the ignored e2e test
`test_asm_layout_slow::layout::batched_matches_alone` (`machinery/asm.rs`,
`compare_layouts`), which builds both layouts for the host and every cross
target of `test_cross_asm_slow.rs` at opt-levels 0, 1, 2, 3, s and z under
`target/typekin-fixtures/` (the single-case crates in
`asm_<target>_o<level>_alone/`, sharing one target directory per
combination). It prints one line per combination, the known differences, and
a summary; any other difference fails with its diff. Known: every probe
where the machine outliner runs (AArch64 at z, which `build` compiles per
case anyway), and a raw/wrapped pair whose probes differ by the same diff (a
shared callee specialized differently batched than alone).
"""

import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TARGETS = [
    "aarch64-unknown-linux-gnu",
    "armv7-unknown-linux-gnueabihf",
    "i686-unknown-linux-gnu",
]


def main() -> int:
    installed = subprocess.run(
        ["rustup", "+nightly", "target", "list", "--installed"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout.split()
    missing = [it for it in TARGETS if it not in installed]
    if missing:
        print(f"missing nightly targets: {' '.join(missing)}", file=sys.stderr)
        return 1
    version = subprocess.run(
        ["rustc", "+nightly", "-V"], check=True, capture_output=True, text=True
    ).stdout.strip()
    print(version, flush=True)
    return subprocess.run(
        [
            "cargo",
            "+nightly",
            "test",
            "--locked",
            "-p",
            "typekin-macro",
            "--test",
            "e2e",
            "--",
            "--ignored",
            "--exact",
            "--nocapture",
            "test_asm_layout_slow::layout::batched_matches_alone",
        ],
        cwd=ROOT,
        check=False,
    ).returncode


if __name__ == "__main__":
    sys.exit(main())
