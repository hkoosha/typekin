#!/usr/bin/env python3
"""Compares probe pairs of one Rust snippet in assembly, per target and
opt-level: a quick answer to "does LLVM fold this?" before writing an
assembly case (ADR 0040).

The snippet declares pairs of `#[unsafe(no_mangle)] #[inline(never)]`
functions named `raw_<name>` and `wrapped_<name>` (typekin types are
allowed; the snippet compiles in a scratch crate depending on the
workspace's `typekin`, `target/typekin-scratch/`). Each target is compiled
to an object, never linked or run, with the assembly fixtures' release
profile (one codegen unit, `panic = "abort"`, overflow checks off), and
read with the nightly sysroot's `llvm-nm` and `llvm-objdump`. Per pair it
prints the instruction counts and whether the normalized instructions are
equal; probes LLVM merged into one address are equal.

    just asm-probe snippet.rs
    python3 xscript/snippets/asm_probe.py snippet.rs --targets aarch64,armv7 --levels 1,s,z --diff
    TYPEKIN_TEST_FLAGS=unsafe__always_required python3 xscript/snippets/asm_probe.py snippet.rs --features nightly

A type of the snippet uses `unsafe` with `overlay = unsafe`;
`TYPEKIN_TEST_FLAGS=unsafe__always_required` makes every type use it.

Targets: `host` (x86_64-unknown-linux-gnu), `aarch64`, `armv7`, `i686`
(the nightly targets `just init` installs), or full triples. This is a
probe, not a test: a finding that matters becomes an `asm_case_*.rs` case.
"""

import argparse
import re
import subprocess
import sys
from pathlib import Path

import scratch_crate

TARGETS = {
    "host": "x86_64-unknown-linux-gnu",
    "aarch64": "aarch64-unknown-linux-gnu",
    "armv7": "armv7-unknown-linux-gnueabihf",
    "i686": "i686-unknown-linux-gnu",
}
PROFILE = """[profile.release]
codegen-units = 1
debug = false
incremental = false
lto = false
overflow-checks = false
panic = "abort"
"""
PADDING = re.compile(r"^(nop|int3|data16|cs nop|xchg\s+%ax,%ax)")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("file", help="the snippet, or - for stdin")
    parser.add_argument("--targets", default="host,aarch64,armv7,i686")
    parser.add_argument("--levels", default="1,2,3,s,z")
    parser.add_argument("--diff", action="store_true", help="print differing pairs")
    scratch_crate.add_features_option(parser)
    parser.add_argument("--name", default="asm_probe", help="scratch crate name")
    arguments = parser.parse_args()

    snippet = sys.stdin.read() if arguments.file == "-" else Path(arguments.file).read_text()
    pairs = sorted(set(re.findall(r"fn\s+raw_(\w+)", snippet)) & set(re.findall(r"fn\s+wrapped_(\w+)", snippet)))
    if not pairs:
        sys.stderr.write("no `raw_<name>`/`wrapped_<name>` function pairs in the snippet\n")
        return 2
    directory = scratch_crate.write(
        arguments.name, snippet, profile=PROFILE, features=arguments.features
    )
    tools = sysroot_tools()

    rows = []
    failed = False
    for target in arguments.targets.split(","):
        triple = TARGETS.get(target, target)
        for level in arguments.levels.split(","):
            obj = build(directory, triple, level)
            if obj is None:
                failed = True
                continue
            functions = disassemble(tools, obj)
            for pair in pairs:
                raw = functions.get(f"raw_{pair}")
                wrapped = functions.get(f"wrapped_{pair}")
                if raw is None or wrapped is None:
                    rows.append((pair, target, level, "-", "-", "missing"))
                    continue
                same = raw == wrapped
                rows.append((pair, target, level, len(raw), len(wrapped), "same" if same else "DIFF"))
                if arguments.diff and not same:
                    print(f"--- raw_{pair} ({target}, opt-level {level})")
                    print("\n".join(raw))
                    print(f"+++ wrapped_{pair}")
                    print("\n".join(wrapped))
                    print()
    print(f"{'pair':<28} {'target':<8} {'level':<5} {'raw':>4} {'wrapped':>7}  result")
    for pair, target, level, raw, wrapped, result in rows:
        print(f"{pair:<28} {target:<8} {level:<5} {raw:>4} {wrapped:>7}  {result}")
    return 1 if failed else 0


def sysroot_tools() -> Path:
    sysroot = subprocess.run(
        ["rustc", scratch_crate.nightly(), "--print", "sysroot"],
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()
    host = subprocess.run(
        ["rustc", scratch_crate.nightly(), "-vV"],
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    triple = re.search(r"^host: (\S+)", host, re.M).group(1)
    return Path(sysroot) / "lib" / "rustlib" / triple / "bin"


def build(
    directory: Path,
    triple: str,
    level: str,
) -> Path | None:
    """The object of the crate for `triple` at opt-level `level`."""
    obj = directory / f"probe-{triple}-o{level}.o"
    env = scratch_crate.environment()
    env["CARGO_PROFILE_RELEASE_OPT_LEVEL"] = level
    result = scratch_crate.cargo(
        directory,
        "rustc",
        "--release",
        "--target",
        triple,
        "--target-dir",
        str(directory / f"target-o{level}"),
        "--",
        f"--emit=obj={obj}",
        "-Zfunction-sections=no",
        "-Clinker=true",
        env=env,
    )
    if result.returncode != 0:
        sys.stderr.write(f"build failed for {triple} at opt-level {level}:\n{result.stderr}\n")
        return None
    return obj


def disassemble(
    tools: Path,
    obj: Path,
) -> dict[str, list[str]]:
    """Per function symbol, its normalized instructions; symbols at one
    address share them."""
    symbols = subprocess.run(
        [str(tools / "llvm-nm"), "--defined-only", "--format=sysv", str(obj)],
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    by_address: dict[int, list[str]] = {}
    for line in symbols.splitlines():
        fields = [it.strip() for it in line.split("|")]
        if len(fields) < 4 or not (fields[3] == "FUNC" or fields[2] in ("T", "t")):
            continue
        try:
            address = int(fields[1], 16)
        except ValueError:
            continue
        by_address.setdefault(address, []).append(fields[0])
    listing = subprocess.run(
        [str(tools / "llvm-objdump"), "-d", "--no-show-raw-insn", "--no-leading-addr", str(obj)],
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    functions: dict[str, list[str]] = {}
    current: list[str] | None = None
    for line in listing.splitlines():
        header = re.match(r"^(?:[0-9a-f]+ )?<([^>]+)>:", line)
        if header:
            current = functions.setdefault(header.group(1), [])
            continue
        text = line.strip()
        if current is None or not text or text.endswith(":"):
            continue
        text = re.sub(r"\s+", " ", text)
        text = re.sub(r"<[^>]*>", "<..>", text)
        text = re.sub(r"\b0x[0-9a-f]+\b", "0x?", text) if re.match(r"^(b|bl|j|call|jmp)\b", text) else text
        if PADDING.match(text):
            continue
        current.append(text)
    for names in by_address.values():
        listed = next((functions[it] for it in names if it in functions), None)
        if listed is not None:
            for name in names:
                functions.setdefault(name, listed)
    return functions


if __name__ == "__main__":
    sys.exit(main())
