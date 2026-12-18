#!/usr/bin/env python3
"""The ADR 0032 and ADR 0030 measurement: the cost of a text's declarative
constraints at runtime (the character scan, appending edits, ingress from a
`&str` or a `String`) and at expansion.

It writes four crates under `target/text_bench/<label>/` against the typekin
at `--typekin` (default: this repository). Run it once on the commit before
the change and once on the change, with distinct labels, and compare:

    git archive <before> | tar -x -C /tmp/typekin-before
    python3 xscript/text_bench.py --label before \
        --typekin /tmp/typekin-before
    python3 xscript/text_bench.py --label after

- `facet` (binary, release): `try_make` of a 63-byte slug through
  `chars = [ascii_lowercase, ascii_digit, '-']` on a `&'static str` text
  (no allocation), accepted with `error = ()` and rejected at its last byte
  with `error = Name`; a 66-byte text with characters above ASCII through
  `chars = [ascii_lowercase, 'é', '€']`; and 100 000 `try_push` calls on a
  `String` text with `len` and `forbid`/`allow`, inline (`field_push`) and
  under `with = external` through the facet crate's `TextEdit` (`facet_field_push`), each
  an `#[inline(never)]` push (needs `typekin/facet_alloc`). Each call is timed
  as the best of 7 batches of 5 000 000 (a push: the best of 7 loops), in
  nanoseconds per call. Then the release assembly of each probe function
  (x86-64 Intel syntax, `--emit asm`): its instructions, labels and
  directives not counted; `merged` where LLVM folded it into an identical
  probe.
- `ingress` (binary, release, a counting global allocator, `serde` with
  `alloc`): the allocations and reallocations of one accepted (`abc-123`)
  and one rejected (`abc-12X`) input through `try_from_str`, `FromStr`,
  `TryFrom<&str>` (a `String` text), `TryFrom<String>` (a `Box<str>` text,
  from a `String` with spare capacity), and `Deserialize` from a borrowed
  `&str` (a `Box<str>` text, Serde's `StrDeserializer` with an error that
  keeps nothing); and `try_from_str` rejecting a 4096-byte text at its last
  byte, the best of 7 batches of 100 000 calls, in ns per call.
- `many` (library): 100 text types with `len`, `chars`, `forbid`, and
  `case`, one member above ASCII. `cargo check` after touching `lib.rs`, the
  median of `--runs`, with dependencies already built; and the average
  expansion of `#[typekin::text]` in bytes (`-Zmacro-stats`).
- `big` (library): one text type whose `chars` lists 3000 characters
  (U+4E00 on). `cargo check` as for `many`.
"""

import argparse
import re
import shutil
import statistics
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

FACET = r"""#![allow(dead_code, clippy::needless_return)]

use std::hint::black_box;
use std::time::Instant;

use typekin::facet::TextEdit as _;

#[typekin::text(chars = [ascii_lowercase, ascii_digit, '-'])]
pub struct Slug(&'static str);

#[typekin::text(chars = [ascii_lowercase, ascii_digit, '-'], error = SlugNError)]
pub struct SlugN(&'static str);

#[typekin::text(chars = [ascii_lowercase, 'é', '€'], error = AccError)]
pub struct Acc(&'static str);

#[typekin::text(len = ..=100000, forbid = ascii_control, allow = '\t', error = FieldError)]
pub struct Field(String);

#[typekin::text(len = ..=100000, forbid = ascii_control, allow = '\t', error = FacetFieldError, with = external)]
pub struct FacetField(String);

#[inline(never)]
pub fn slug_ok(value: &'static str) -> bool {
    return Slug::try_make(value).is_ok();
}

#[inline(never)]
pub fn slugn_err(value: &'static str) -> Option<usize> {
    return match SlugN::try_make(value) {
        Err(SlugNError::Chars { offset, .. }) => Some(offset),
        _ => None,
    };
}

#[inline(never)]
pub fn field_push(field: Field, pushed: char) -> Result<Field, FieldError> {
    return field.try_push(pushed);
}

#[inline(never)]
pub fn facet_field_push(field: FacetField, pushed: char) -> Result<FacetField, FacetFieldError> {
    return field.try_push(pushed);
}

#[inline(never)]
pub fn acc_ok(value: &'static str) -> bool {
    return Acc::try_make(value).is_ok();
}

fn bench(name: &str, call: impl Fn() -> bool) {
    let mut best = f64::MAX;
    for _ in 0..7 {
        let calls = 5_000_000u32;
        let start = Instant::now();
        let mut count = 0u32;
        for _ in 0..calls {
            count += call() as u32;
        }
        black_box(count);
        best = best.min(start.elapsed().as_nanos() as f64 / calls as f64);
    }
    println!("{name} {best:.2}");
}

fn main() {
    let slug = "the-quick-brown-fox-jumps-over-the-lazy-dog-0123456789-abcdefgh";
    let bad = "the-quick-brown-fox-jumps-over-the-lazy-dog-0123456789-abcdefgH";
    let accented = "leséléphantscoutent€€€trescherleséléphantscoutent€€€trescher";
    assert_eq!(slug.len(), 63);
    assert!(slug_ok(slug));
    assert_eq!(slugn_err(bad), Some(62));
    assert!(acc_ok(accented));
    bench("slug_ok", || slug_ok(black_box(slug)));
    bench("slugn_err", || slugn_err(black_box(bad)).is_some());
    bench("acc_ok", || acc_ok(black_box(accented)));
    let mut best = f64::MAX;
    for _ in 0..7 {
        let start = Instant::now();
        let mut field = Field::try_make(String::new()).unwrap();
        for index in 0..100_000u32 {
            let pushed = if index % 7 == 0 { '\t' } else { 'x' };
            field = field_push(field, black_box(pushed)).unwrap();
        }
        black_box(field.into_inner().len());
        best = best.min(start.elapsed().as_nanos() as f64 / 100_000.0);
    }
    println!("field_push {best:.2}");
    let mut best = f64::MAX;
    for _ in 0..7 {
        let start = Instant::now();
        let mut field = FacetField::try_make(String::new()).unwrap();
        for index in 0..100_000u32 {
            let pushed = if index % 7 == 0 { '\t' } else { 'x' };
            field = facet_field_push(field, black_box(pushed)).unwrap();
        }
        black_box(field.into_inner().len());
        best = best.min(start.elapsed().as_nanos() as f64 / 100_000.0);
    }
    println!("facet_field_push {best:.2}");
}
"""

PROBES = ["slug_ok", "slugn_err", "acc_ok", "field_push", "facet_field_push"]

INGRESS = r"""#![allow(dead_code, clippy::needless_return)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

/// Counts allocations and reallocations.
struct Counting;

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        return unsafe { System.alloc(layout) };
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) };
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        return unsafe { System.realloc(pointer, layout, size) };
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

#[typekin::text(len = ..=100000, chars = [ascii_lowercase, ascii_digit, '-'], with = serde)]
pub struct Owned(String);

#[typekin::text(len = ..=100000, chars = [ascii_lowercase, ascii_digit, '-'], with = serde)]
pub struct Boxed(Box<str>);

/// A deserializer error that keeps nothing, so it allocates nothing.
#[derive(Debug)]
struct Rejected;

impl std::fmt::Display for Rejected {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return formatter.write_str("rejected");
    }
}

impl std::error::Error for Rejected {}

impl serde::de::Error for Rejected {
    fn custom<T: std::fmt::Display>(_: T) -> Self {
        return Rejected;
    }
}

fn allocations<T>(run: impl FnOnce() -> T) -> usize {
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    black_box(run());
    return ALLOCATIONS.load(Ordering::Relaxed) - before;
}

fn roomy(text: &str) -> String {
    let mut value = String::with_capacity(text.len() + 16);
    value.push_str(text);
    return value;
}

fn deserialized(text: &str) -> Result<Boxed, Rejected> {
    let deserializer: serde::de::value::StrDeserializer<'_, Rejected> =
        serde::de::IntoDeserializer::into_deserializer(text);
    return <Boxed as serde::Deserialize>::deserialize(deserializer);
}

#[inline(never)]
pub fn reject_long(value: &str) -> bool {
    return Owned::try_from_str(value).is_err();
}

fn main() {
    let (good, bad) = ("abc-123", "abc-12X");
    for (name, text) in [("accepted", good), ("rejected", bad)] {
        let counts = [
            ("try_from_str", allocations(|| Owned::try_from_str(text))),
            ("from_str", allocations(|| text.parse::<Owned>())),
            ("try_from_str_ref", allocations(|| Owned::try_from(text))),
            ("box_try_from_string", {
                let value = roomy(text);
                allocations(|| Boxed::try_from(value))
            }),
            ("deserialize_str", allocations(|| deserialized(text))),
        ];
        for (probe, count) in counts {
            println!("alloc {probe}_{name} {count}");
        }
    }
    let mut long = "a".repeat(4095);
    long.push('X');
    assert!(reject_long(&long));
    let mut best = f64::MAX;
    for _ in 0..7 {
        let calls = 100_000u32;
        let start = Instant::now();
        let mut count = 0u32;
        for _ in 0..calls {
            count += reject_long(black_box(&long)) as u32;
        }
        black_box(count);
        best = best.min(start.elapsed().as_nanos() as f64 / calls as f64);
    }
    println!("time reject_4096 {best:.2}");
}
"""


def many() -> str:
    return "\n".join(
        f"""#[typekin::text(
    len = 1..=64,
    chars = [ascii_alphanumeric, '-', '_', 'é'],
    forbid = ['x', 'y'],
    case = lower,
    error = T{index}Error,
)]
pub struct T{index}(String);
"""
        for index in range(100)
    )


def big() -> str:
    chars = ", ".join(f"'{chr(0x4E00 + it)}'" for it in range(3000))
    return f"#[typekin::text(chars = [{chars}], error = BigError)]\n" \
        "pub struct Big(String);\n"


def manifest(
    name: str,
    typekin: Path,
    features: str,
    extra: str,
) -> str:
    return f"""[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
typekin = {{ path = "{typekin / 'typekin'}", features = [{features}] }}
{extra}"""


def write_crate(
    work: Path,
    typekin: Path,
    name: str,
    file: str,
    text: str,
    features: str = "",
    extra: str = "",
) -> Path:
    crate = work / name
    if crate.exists():
        shutil.rmtree(crate)
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text(manifest(f"text_bench_{name}", typekin, features, extra))
    (crate / "src" / file).write_text(text)
    return crate


def cargo(
    work: Path,
    crate: Path,
    *args: str,
    capture: bool = False,
) -> str:
    command = [
        "cargo",
        "+nightly",
        *args[:1],
        "--offline",
        "--quiet",
        "--manifest-path",
        str(crate / "Cargo.toml"),
        "--target-dir",
        str(work / "target"),
        *args[1:],
    ]
    return subprocess.run(
        command, check=True, capture_output=capture, text=True
    ).stdout


def timed_check(
    work: Path,
    crate: Path,
    runs: int,
) -> float:
    """The median wall time of `cargo check` after touching `lib.rs`."""
    cargo(work, crate, "check")
    times = []
    for _ in range(runs):
        (crate / "src" / "lib.rs").touch()
        start = time.perf_counter()
        cargo(work, crate, "check")
        times.append(time.perf_counter() - start)
    return statistics.median(times)


def expansion_bytes(
    work: Path,
    crate: Path,
) -> str:
    (crate / "src" / "lib.rs").touch()
    output = subprocess.run(
        [
            "cargo",
            "+nightly",
            "rustc",
            "--offline",
            "--quiet",
            "--manifest-path",
            str(crate / "Cargo.toml"),
            "--target-dir",
            str(work / "target"),
            "--",
            "-Zmacro-stats",
        ],
        check=True,
        capture_output=True,
        text=True,
    ).stderr
    for line in output.splitlines():
        if "#[typekin::text]" in line:
            return line.split()[-1]
    raise RuntimeError("no #[typekin::text] in -Zmacro-stats")


def instructions(
    work: Path,
    crate: Path,
) -> dict[str, int | str]:
    """Each probe's instructions in the release assembly; `merged` where
    LLVM folded it into an identical probe."""
    cargo(
        work,
        crate,
        "rustc",
        "--release",
        "--",
        "--emit",
        "asm",
        "-C",
        "llvm-args=-x86-asm-syntax=intel",
    )
    # The newest: a rerun under the same label leaves the previous one.
    asm = max(
        (work / "target").glob("release/**/text_bench_facet*.s"),
        key=lambda it: it.stat().st_mtime,
    )
    lines = asm.read_text().splitlines()
    counts = {}
    for probe in PROBES:
        label = re.compile(rf"^_\S*text_bench_facet{len(probe)}{probe}:$")
        start = next(
            (index for index, it in enumerate(lines) if label.match(it)), None
        )
        if start is None:
            # LLVM merged it into an identical probe, whose calls it takes.
            counts[probe] = "merged"
            continue
        count = 0
        for line in lines[start + 1 :]:
            if line.startswith(".Lfunc_end"):
                break
            body = line.strip()
            if body and not body.startswith(".") and not body.endswith(":"):
                count += 1
        counts[probe] = count
    return counts


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--label", default="current")
    parser.add_argument("--typekin", type=Path, default=ROOT)
    args = parser.parse_args()
    typekin = args.typekin.resolve()
    work = ROOT / "target" / "text_bench" / args.label

    facet = write_crate(
        work, typekin, "facet", "main.rs", FACET, '"facet_alloc"'
    )
    cargo(work, facet, "build", "--release")
    output = subprocess.run(
        [str(work / "target" / "release" / "text_bench_facet")],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    counts = instructions(work, facet)
    print("| probe | ns per call | instructions |")
    print("| --- | --- | --- |")
    for line in output.splitlines():
        probe, nanos = line.split()
        print(f"| {probe} | {nanos} | {counts.get(probe, '')} |", flush=True)

    ingress = write_crate(
        work,
        typekin,
        "ingress",
        "main.rs",
        INGRESS,
        extra='serde = { version = "1", default-features = false, '
        'features = ["alloc"] }\n',
    )
    cargo(work, ingress, "build", "--release")
    output = subprocess.run(
        [str(work / "target" / "release" / "text_bench_ingress")],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    print()
    print("| ingress | allocations or ns per call |")
    print("| --- | --- |")
    for line in output.splitlines():
        _, probe, value = line.split()
        print(f"| {probe} | {value} |", flush=True)

    print()
    print("| crate | `check` s | expansion B per type |")
    print("| --- | --- | --- |")
    for name, text in [("many", many()), ("big", big())]:
        crate = write_crate(work, typekin, name, "lib.rs", text)
        check = timed_check(work, crate, args.runs)
        print(
            f"| {name} | {check:.2f} | {expansion_bytes(work, crate)} |",
            flush=True,
        )


if __name__ == "__main__":
    main()
