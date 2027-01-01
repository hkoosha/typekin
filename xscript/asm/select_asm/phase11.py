#!/usr/bin/env python3
"""The ADR 0005 measurement of Phase 11's release-code gain: `+` on a `u32`
with `domain = mul(4)` (congruences), `&` and `<<` on one with
`domain = mul(16)` (known bits), under the default `int` overlay, and the
same operations on a bare `u32`.

It runs `count.py` of the typekin snapshot at `SNAPSHOT` (its own copy, so
the method is the snapshot's) with these probes in place of its own, and
prints each probe's instruction count:

    git archive 33affcc | tar -x -C /tmp/typekin-before
    git archive <after> | tar -x -C /tmp/typekin-after
    python3 xscript/asm/select_asm/phase11.py /tmp/typekin-before before
    python3 xscript/asm/select_asm/phase11.py /tmp/typekin-after after
"""

import importlib.util
import sys
from pathlib import Path

TYPES = """
#[typekin::integral(domain = mul(4))]
pub struct M4(u32);

#[typekin::integral(domain = mul(16))]
pub struct M16(u32);
"""

# Probe name, parameters, result, and body.
PROBES = [
    ("m4_add", "a: M4, b: M4", "M4", "a + b"),
    ("m16_and", "a: M16, b: M16", "M16", "a & b"),
    ("m16_shl", "a: M16, s: u32", "M16", "a << s"),
    ("raw_add", "a: u32, b: u32", "u32", "a + b"),
    ("raw_and", "a: u32, b: u32", "u32", "a & b"),
    ("raw_shl", "a: u32, s: u32", "u32", "a << s"),
]


def main() -> None:
    snapshot, label = Path(sys.argv[1]), sys.argv[2]
    # Older snapshots have it in `xscript/select_asm/`.
    script = next(snapshot.glob("xscript/**/select_asm/count.py"))
    spec = importlib.util.spec_from_file_location("count", script)
    count = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(count)
    count.TYPES = TYPES
    count.PROBES = PROBES
    sys.argv = [sys.argv[0], "--label", label, "--typekin", str(snapshot)]
    count.main()


if __name__ == "__main__":
    main()
