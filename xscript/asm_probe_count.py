#!/usr/bin/env python3
"""Instruction counts of assembly probes in the host fixture crates (ADR
0040), for the counts the ADRs cite beside a comparison: ADR 0027 (the
inline `Rescale` map against hand-written arithmetic), ADR 0028 (a
bitflag's `|` under a function of its domain, with the callback's calls), and ADR
0032 (the text character scan).

The e2e assembly tests build host crates per opt-level under
`target/typekin-fixtures/`, `asm_host_o<level>` and, for the cases with
typekin's `unsafe` feature, `asm_host_o<level>_unsafe`; build them first, then
count, from the repository root:

    cargo +nightly test --locked --test e2e -- \
        test_facet_asm_slow test_flag_ops_asm_slow test_text_scan_asm_slow
    python3 xscript/asm_probe_count.py \
        raw_rescale_written wrapped_rescale_primitive \
        --calls grant_valid

With no probe names it counts the probes of the three cases above. Per
probe and opt-level it prints the instructions of the probe's body, cut at
its `nm` size, without the trailing `nop`/`int3` padding (`objdump`, AT&T
syntax, as the tests read it), the calls to symbols containing `--calls`,
and `=name` where the probe shares its address with an earlier probe of the
list (LLVM merged identical bodies).
"""

import argparse
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LEVELS = ["0", "1", "2", "3", "s", "z"]
PROBES = [
    "raw_rescale_written",
    "wrapped_rescale_primitive",
    "raw_flag_enum_union",
    "wrapped_flag_enum_union",
    "raw_flag_enum_union_twice",
    "raw_flag_value_union",
    "wrapped_flag_value_union",
    "raw_text_scan_make",
    "written_text_scan_make",
    "wrapped_text_scan_make",
    "raw_text_scan_mask",
]
PADDING = re.compile(r"^(nop|int3|data16|cs nop|xchg\s+%ax,%ax)")


def symbols(binary: Path) -> dict[str, tuple[int, int]]:
    """Each function symbol's address and size."""
    listing = subprocess.run(
        ["nm", "--format=sysv", "--defined-only", str(binary)],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    result = {}
    for line in listing.splitlines():
        fields = [it.strip() for it in line.split("|")]
        if len(fields) < 5 or not fields[1] or not fields[4]:
            continue
        result[fields[0]] = (int(fields[1], 16), int(fields[4], 16))
    return result


def instructions(
    binary: Path,
    address: int,
    size: int,
) -> list[str]:
    """The instructions from `address` for `size` bytes, padding dropped."""
    listing = subprocess.run(
        [
            "objdump",
            "-d",
            "--no-show-raw-insn",
            f"--start-address={address:#x}",
            f"--stop-address={address + size:#x}",
            str(binary),
        ],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    result = []
    for line in listing.splitlines():
        found = re.match(r"^\s+[0-9a-f]+:\s+(\S.*)$", line)
        if found:
            result.append(found.group(1).strip())
    while result and PADDING.match(result[-1]):
        result.pop()
    return result


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("probes", nargs="*", default=PROBES)
    parser.add_argument("--calls", default=None)
    parser.add_argument("--levels", nargs="*", default=LEVELS)
    arguments = parser.parse_args()

    fixtures = ROOT / "target" / "typekin-fixtures"
    width = max(len(it) for it in arguments.probes)
    print(f"{'probe':<{width}}  " + "  ".join(f"o{it:<9}" for it in arguments.levels))
    table = {it: [] for it in arguments.probes}
    for level in arguments.levels:
        found = {}
        for name in (f"asm_host_o{level}_unsafe", f"asm_host_o{level}"):
            binary = (
                fixtures / f"asm_host_o{level}" / "target" / "release" / name
            )
            for symbol, place in symbols(binary).items():
                found[symbol] = (binary, *place)
        seen: dict[tuple[Path, int], str] = {}
        for probe in arguments.probes:
            binary, address, size = found[probe]
            body = instructions(binary, address, size)
            cell = str(len(body))
            if arguments.calls is not None:
                calls = sum(
                    1 for it in body if it.startswith("call") and arguments.calls in it
                )
                cell += f"/{calls}c"
            if (binary, address) in seen:
                cell += f" ={seen[binary, address]}"
            else:
                seen[binary, address] = probe
            table[probe].append(cell)
    for probe, cells in table.items():
        print(f"{probe:<{width}}  " + "  ".join(f"{it:<10}" for it in cells))


if __name__ == "__main__":
    main()
