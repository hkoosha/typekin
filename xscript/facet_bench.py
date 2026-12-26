#!/usr/bin/env python3
"""The ADR 0038 gate: the same crate built `without = external` and `with = external`.

Three workloads (`--workload`):
- `integer` (default): N integer-backed types cycling through `SHAPES`, the
  historical series;
- `small`: one small application, a handful of types of every family (N is
  ignored and printed as the type count);
- `mixed`: an application-shaped crate of N declarations cycling through
  integers with friend operators, constrained `String` texts that are
  appended to, bitflags with their set algebra, floats, and Serde on some
  types.

For each workload and N it writes two binary crates under `target/facet_bench/`
that differ only in the explicit mode, the prelude import, and the `typekin`
features the declarations need (`facet` and `facet_alloc`/`facet_serde`). Every type
is used by `main`, through `black_box`, so a release build keeps what each
type needs.

For ADR 0041 gate M use `python3 xscript/facet_bench.py --gate 13`.
This skips release builds and uses the macro_cost_bench driver and its shared
Cargo target: full-crate expansion bytes (`-Zunpretty=expanded`), check wall
time and pass timings, best of `--runs`, incremental compilation off.

Without `--gate`, measured per crate:
- cold: `cargo build --release` in a fresh target directory, dependencies
  included (one run; `--cold` turns it on);
- warm: `cargo check` and `cargo build --release` wall time after touching
  `main.rs` with dependencies built (the median of `--runs`);
- the stripped release binary and its `.text` section;
- the typekin expansion (`expandem --fix`): bytes and non-blank lines.

It prints the revision, toolchain, host, and sample count first. Run from the
repository root: `python3 xscript/facet_bench.py 50 200`,
`python3 xscript/facet_bench.py --workload mixed --cold 40`.
"""

import argparse
import os
import platform
import shutil
import statistics
import subprocess
import time
from pathlib import Path

import macro_cost_bench as macro_cost

ROOT = Path(__file__).resolve().parents[1]
WORK = ROOT / "target" / "facet_bench"

# (overlay or None, raw type, domain or None): cycle through these.
SHAPES = [
    (None, "u32", None),
    (None, "u16", "1..=1000"),
    (None, "i32", "-100..=100"),
    (None, "u8", "..=100"),
    (None, "u64", "1.."),
    ("sequential", "u32", "1..=1000000"),
    ("sequential", "i64", None),
    ("wrapping", "u16", None),
    ("circular", "u32", None),
    ("delta", "i32", None),
    ("point", "u64", None),
    ("counter", "u32", "1.."),
    ("counter", "u16", "1..=1000"),
]


def declaration(index: int, facet: bool) -> str:
    """One type and a function that uses it."""
    overlay, raw, domain = SHAPES[index % len(SHAPES)]
    keys = [macro_cost.mode(facet)]
    if overlay is not None:
        keys.append(f"overlay = {overlay}")
    if domain is not None:
        keys.append(f"domain = {domain}")
    attribute = f"#[typekin::integral({', '.join(keys)})]"
    name = f"T{index}"
    uses = [
        f"let it = {name}::try_make(black_box(1 as {raw})).ok()?;",
        "let mut sum = it.try_into_u8().is_ok() as u64;",
    ]
    # Restricted overlays do not expose the bit forwards. Use a checked
    # operator on validated integers without opting into extra forward groups.
    if overlay in (None, "wrapping"):
        uses.append("sum += it.count_ones() as u64;")
        uses.append("sum += it.leading_zeros() as u64;")
    if overlay is None and domain is not None:
        uses.append(
            "sum += it.checked_add(black_box(it)).is_some() as u64;"
        )
    if overlay == "counter":
        uses.append("sum += it.checked_next().is_some() as u64;")
    body = "\n    ".join(uses)
    return f"""{attribute}
pub struct {name}({raw});

#[inline(never)]
fn use_{index}() -> Option<u64> {{
    {body}
    return Some(sum);
}}
"""


def mixed_declaration(index: int, facet: bool) -> str:
    """One declaration of the mixed workload and a function that uses it."""
    mode = macro_cost.mode(facet)
    name = f"M{index}"
    kind = index % 5
    if kind == 0:
        return f"""#[typekin::integral({mode}, domain = 1..=1000)]
pub struct {name}(u16);

#[typekin::integral({mode}, domain = ..=100, friend = Math for {name})]
pub struct {name}Off(u16);

#[inline(never)]
fn use_{index}() -> Option<u64> {{
    let it = {name}::try_make(black_box(7)).ok()?;
    let off = {name}Off::try_make(black_box(3)).ok()?;
    let sum = (off + it).raw() as u64 + (it + black_box(5u16)).raw() as u64;
    return Some(sum + it.checked_add(it).is_some() as u64);
}}
"""
    if kind == 1:
        return f"""#[typekin::text({mode}, len = 1..=16, chars = ascii_lowercase)]
pub struct {name}(String);

#[inline(never)]
fn use_{index}() -> Option<u64> {{
    let it = {name}::try_from_str(black_box("ab")).ok()?;
    let it = it.try_push_str(black_box("cd")).ok()?;
    let it = it.try_push(black_box('e')).ok()?;
    return Some(it.len() as u64);
}}
"""
    if kind == 2:
        return f"""#[typekin::bitflag({mode}, repr = u8)]
pub enum {name} {{
    Read = 1,
    Write = 2,
    Exec = 4,
}}

#[inline(never)]
fn use_{index}() -> Option<u64> {{
    let set = {name}::Read | black_box({name}::Write);
    return Some(set.contains({name}::Write) as u64 + set.bits() as u64);
}}
"""
    if kind == 3:
        return f"""#[typekin::ieee_float({mode}, domain = 0.0..=1.0)]
pub struct {name}(f64);

#[inline(never)]
fn use_{index}() -> Option<u64> {{
    let it = {name}::try_make(black_box(0.25)).ok()?;
    return Some((it.raw() * 100.0) as u64);
}}
"""
    serde_mode = "with = [external, serde]" if facet else f"{mode}, with = serde"
    return f"""#[typekin::integral(domain = 1..=1023, {serde_mode})]
pub struct {name}(u16);

#[inline(never)]
fn use_{index}() -> Option<u64> {{
    let it = {name}::try_make(black_box(80)).ok()?;
    return Some(serialized(&it) + it.raw() as u64);
}}
"""


SMALL = 5


def source(count: int, facet: bool, workload: str = "integer") -> str:
    if workload != "integer":
        return mixed_source(count if workload == "mixed" else SMALL, facet)
    return integer_source(count, facet)


def mixed_source(count: int, facet: bool) -> str:
    prelude = "use typekin::facet::prelude::*;\n" if facet else ""
    items = "\n".join(mixed_declaration(it, facet) for it in range(count))
    calls = "\n    ".join(
        f"total += use_{it}().unwrap_or(0);" for it in range(count)
    )
    return f"""#![allow(dead_code, clippy::needless_return)]

use std::hint::black_box;
{prelude}
/// A Serde serializer that counts the fields it is handed, so the
/// generated `Serialize` impls are instantiated and kept.
fn serialized<T: serde::Serialize>(it: &T) -> u64 {{
    return it.serialize(Counter).unwrap_or(0);
}}

struct Counter;

impl serde::Serializer for Counter {{
    type Ok = u64;
    type Error = serde::de::value::Error;
    type SerializeSeq = serde::ser::Impossible<u64, Self::Error>;
    type SerializeTuple = serde::ser::Impossible<u64, Self::Error>;
    type SerializeTupleStruct = serde::ser::Impossible<u64, Self::Error>;
    type SerializeTupleVariant = serde::ser::Impossible<u64, Self::Error>;
    type SerializeMap = serde::ser::Impossible<u64, Self::Error>;
    type SerializeStruct = serde::ser::Impossible<u64, Self::Error>;
    type SerializeStructVariant = serde::ser::Impossible<u64, Self::Error>;
    fn serialize_bool(self, v: bool) -> Result<u64, Self::Error> {{ Ok(v as u64) }}
    fn serialize_i8(self, v: i8) -> Result<u64, Self::Error> {{ Ok(v as u64) }}
    fn serialize_i16(self, v: i16) -> Result<u64, Self::Error> {{ Ok(v as u64) }}
    fn serialize_i32(self, v: i32) -> Result<u64, Self::Error> {{ Ok(v as u64) }}
    fn serialize_i64(self, v: i64) -> Result<u64, Self::Error> {{ Ok(v as u64) }}
    fn serialize_u8(self, v: u8) -> Result<u64, Self::Error> {{ Ok(v as u64) }}
    fn serialize_u16(self, v: u16) -> Result<u64, Self::Error> {{ Ok(v as u64) }}
    fn serialize_u32(self, v: u32) -> Result<u64, Self::Error> {{ Ok(v as u64) }}
    fn serialize_u64(self, v: u64) -> Result<u64, Self::Error> {{ Ok(v) }}
    fn serialize_f32(self, v: f32) -> Result<u64, Self::Error> {{ Ok(v as u64) }}
    fn serialize_f64(self, v: f64) -> Result<u64, Self::Error> {{ Ok(v as u64) }}
    fn serialize_char(self, v: char) -> Result<u64, Self::Error> {{ Ok(v as u64) }}
    fn serialize_str(self, v: &str) -> Result<u64, Self::Error> {{ Ok(v.len() as u64) }}
    fn serialize_bytes(self, v: &[u8]) -> Result<u64, Self::Error> {{ Ok(v.len() as u64) }}
    fn serialize_none(self) -> Result<u64, Self::Error> {{ Ok(0) }}
    fn serialize_some<T: ?Sized + serde::Serialize>(self, v: &T) -> Result<u64, Self::Error> {{ v.serialize(self) }}
    fn serialize_unit(self) -> Result<u64, Self::Error> {{ Ok(0) }}
    fn serialize_unit_struct(self, _: &'static str) -> Result<u64, Self::Error> {{ Ok(0) }}
    fn serialize_unit_variant(self, _: &'static str, i: u32, _: &'static str) -> Result<u64, Self::Error> {{ Ok(i as u64) }}
    fn serialize_newtype_struct<T: ?Sized + serde::Serialize>(self, _: &'static str, v: &T) -> Result<u64, Self::Error> {{ v.serialize(self) }}
    fn serialize_newtype_variant<T: ?Sized + serde::Serialize>(self, _: &'static str, _: u32, _: &'static str, v: &T) -> Result<u64, Self::Error> {{ v.serialize(self) }}
    fn serialize_seq(self, _: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {{ Err(serde::ser::Error::custom("seq")) }}
    fn serialize_tuple(self, _: usize) -> Result<Self::SerializeTuple, Self::Error> {{ Err(serde::ser::Error::custom("tuple")) }}
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self::SerializeTupleStruct, Self::Error> {{ Err(serde::ser::Error::custom("tuple")) }}
    fn serialize_tuple_variant(self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<Self::SerializeTupleVariant, Self::Error> {{ Err(serde::ser::Error::custom("tuple")) }}
    fn serialize_map(self, _: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {{ Err(serde::ser::Error::custom("map")) }}
    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self::SerializeStruct, Self::Error> {{ Err(serde::ser::Error::custom("struct")) }}
    fn serialize_struct_variant(self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<Self::SerializeStructVariant, Self::Error> {{ Err(serde::ser::Error::custom("struct")) }}
}}

{items}
fn main() {{
    let mut total = 0u64;
    {calls}
    println!("{{total}}");
}}
"""


def integer_source(count: int, facet: bool) -> str:
    prelude = "use typekin::facet::prelude::*;\n" if facet else ""
    items = "\n".join(declaration(it, facet) for it in range(count))
    calls = "\n    ".join(
        f"total += use_{it}().unwrap_or(0);" for it in range(count)
    )
    return f"""#![allow(dead_code, clippy::needless_return)]

use std::hint::black_box;
{prelude}
{items}
fn main() {{
    let mut total = 0u64;
    {calls}
    println!("{{total}}");
}}
"""


def manifest(name: str, facet: bool, workload: str = "integer") -> str:
    extra = () if workload == "integer" else ("facet_alloc", "facet_serde")
    serde = 'serde = "1"' if workload != "integer" else ""
    return f"""[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
{macro_cost.dependency(ROOT, facet, *extra)}
{serde}

[profile.release]
strip = true
"""


def write_crate(count: int, facet: bool, workload: str = "integer") -> Path:
    prefix = "bench" if workload == "integer" else f"bench_{workload}"
    name = f"{prefix}_{'facet' if facet else 'inline'}_{count}"
    crate = WORK / name
    if crate.exists():
        shutil.rmtree(crate)
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text(manifest(name, facet, workload))
    shutil.copy(ROOT / "Cargo.lock", crate / "Cargo.lock")
    (crate / "src" / "main.rs").write_text(source(count, facet, workload))
    return crate


def cargo(crate: Path, *args: str, target: Path = WORK / "target") -> float:
    """Wall time of one cargo command in `crate`."""
    command = [
        "cargo",
        f"+{macro_cost.NIGHTLY}",
        *args,
        "--offline",
        "--quiet",
        "--manifest-path",
        str(crate / "Cargo.toml"),
        "--target-dir",
        str(target),
    ]
    start = time.perf_counter()
    subprocess.run(command, check=True)
    return time.perf_counter() - start


def timed(crate: Path, runs: int, *args: str) -> float:
    """The median wall time of `args` after touching `main.rs`."""
    cargo(crate, *args)
    times = []
    for _ in range(runs):
        (crate / "src" / "main.rs").touch()
        times.append(cargo(crate, *args))
    return statistics.median(times)


def text_size(binary: Path) -> int:
    output = subprocess.run(
        ["size", "-A", str(binary)], check=True, capture_output=True, text=True
    ).stdout
    for line in output.splitlines():
        fields = line.split()
        if fields and fields[0] == ".text":
            return int(fields[1])
    raise RuntimeError(f"no .text in {binary}")


def expansion(crate: Path) -> tuple[int, int]:
    output = subprocess.run(
        ["expandem", "--fix", str(crate / "src" / "main.rs"), "typekin::**"],
        check=True,
        capture_output=True,
        text=True,
        cwd=crate,
    ).stdout
    lines = sum(1 for line in output.splitlines() if line.strip())
    return len(output.encode()), lines


def cold(crate: Path) -> float:
    """`cargo build --release` in a fresh target directory: the consumer
    and every dependency, typekin's proc macro included."""
    target = WORK / "cold-target"
    if target.exists():
        shutil.rmtree(target)
    seconds = cargo(crate, "build", "--release", target=target)
    shutil.rmtree(target)
    return seconds


def measure(count: int, facet: bool, runs: int, workload: str, with_cold: bool) -> dict:
    crate = write_crate(count, facet, workload)
    cold_build = cold(crate) if with_cold else None
    check = timed(crate, runs, "check")
    release = timed(crate, runs, "build", "--release")
    binary = WORK / "target" / "release" / crate.name
    expanded_bytes, expanded_lines = expansion(crate)
    return {
        "cold": cold_build,
        "check": check,
        "release": release,
        "binary": binary.stat().st_size,
        "text": text_size(binary),
        "expanded_bytes": expanded_bytes,
        "expanded_lines": expanded_lines,
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("counts", type=int, nargs="*", default=[SMALL])
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument(
        "--workload", choices=["integer", "small", "mixed"], default="integer"
    )
    options = parser.add_mutually_exclusive_group()
    options.add_argument("--cold", action="store_true")
    options.add_argument("--gate", action="store_true", help="check and expansion only (ADR 0041)")
    args = parser.parse_args()
    if args.runs < 1:
        parser.error("--runs must be positive")
    counts = [SMALL] if args.workload == "small" else args.counts
    if args.gate:
        cases = (
            (
                f"{args.workload}{count}",
                facet,
                write_crate(count, facet, args.workload) / "src" / "main.rs",
            )
            for count in counts
            for facet in (False, True)
        )
        macro_cost.report(macro_cost.WORK / "current" / "target", cases, args.runs)
        return
    revision = subprocess.run(
        ["git", "describe", "--always", "--dirty"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    ).stdout.strip()
    rustc = subprocess.run(
        ["rustc", f"+{macro_cost.NIGHTLY}", "-vV"], capture_output=True, text=True
    ).stdout
    version = rustc.splitlines()[0]
    llvm = next(
        (it for it in rustc.splitlines() if it.startswith("LLVM version")), ""
    )
    print(
        f"revision {revision}; {version}; {llvm}; host {platform.machine()} "
        f"{platform.processor() or platform.platform()}, {os.cpu_count()} CPUs; "
        f"workload {args.workload}; warm: median of {args.runs} runs; cold: one "
        f"run\n"
    )
    print(
        "| N | variant | cold `build --release` s | `check` s | "
        "`build --release` s | binary B | `.text` B | expansion B | "
        "expansion lines |"
    )
    print("| --- | --- | --- | --- | --- | --- | --- | --- | --- |")
    for count in counts:
        for facet in (False, True):
            it = measure(count, facet, args.runs, args.workload, args.cold)
            variant = "facet" if facet else "inline"
            cold_build = "-" if it["cold"] is None else f"{it['cold']:.2f}"
            print(
                f"| {count} | {variant} | {cold_build} | {it['check']:.2f} | "
                f"{it['release']:.2f} | {it['binary']} | {it['text']} | "
                f"{it['expanded_bytes']} | {it['expanded_lines']} |",
                flush=True,
            )


if __name__ == "__main__":
    main()
