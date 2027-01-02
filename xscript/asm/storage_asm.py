#!/usr/bin/env python3
"""The ADR 0012 (narrow storage's enum) and ADR 0011 (`int`'s U3)
measurement: the x86-64 code of probes over `overlay = narrow_storage` and over
`int` arithmetic that a proof shows free of overflow, between two typekin
trees, and `size_of::<Option<W>>()` of the narrow types.

Both need `unsafe`, which the builds turn on for every type with
`TYPEKIN_TEST_FLAGS=unsafe__always_required`. It writes one binary crate per tree under
`target/storage_asm/<label>/`
(the same probes against each tree's `typekin`), builds it once per
opt-level with `cargo rustc --release -- --emit asm` (one codegen unit),
runs it for the sizes, and prints per probe and opt-level the instruction
count before and after and whether the instructions are identical (local
labels and this crate's mangled name normalized). Run it from the change,
against the commit before it:

    git archive <before> | tar -x -C /tmp/typekin-before
    python3 xscript/asm/storage_asm.py --before /tmp/typekin-before

`--after` defaults to this repository; `--opt-levels` to `1 2 3 s z`.
"""

import argparse
import os
import re
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

SOURCE = r"""#![allow(dead_code, clippy::needless_return)]

use typekin::prelude::*;

#[typekin::integral(domain = ..=200, overlay = narrow_storage)]
pub struct Pct(u32);

#[typekin::integral(domain = 1..=200, overlay = narrow_storage)]
pub struct Div(u32);

#[typekin::integral(domain = -100..=100, overlay = narrow_storage)]
pub struct Off(i64);

#[typekin::integral(domain = 1000..=1100, overlay = narrow_storage)]
pub struct Far(u32);

#[typekin::integral(domain = 1..=100, overlay = [sequential, narrow_storage])]
pub struct Score(i32);

#[typekin::integral(domain = 1..=1000)]
pub struct A(i32);

#[typekin::integral(domain = -1000..=1000)]
pub struct B(i32);

#[typekin::integral(domain = ..=4_294_967_295)]
pub struct C(u64);

#[typekin::integral(domain = 0..=10 | 100..=1000)]
pub struct D(u32);

#[typekin::integral(domain = ..=100_000)]
pub struct E(u32);

#[typekin::integral(domain = ..=1000)]
pub struct F(u16);

pub static TABLE: [u8; 201] = [7; 201];

macro_rules! probe {
    ($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty $body:block) => {
        #[unsafe(no_mangle)]
        #[inline(never)]
        pub fn $name($($arg: $ty),*) -> $ret $body
    };
}

probe!(narrow_index(p: Pct) -> u8 { TABLE[p.raw() as usize] });
probe!(narrow_index_ref(p: &[Pct], i: usize) -> u8 {
    TABLE[p[i].raw() as usize]
});
probe!(narrow_div(v: u32, d: Div) -> u32 { v / d.raw() });
probe!(narrow_div_ref(v: u32, d: &Div) -> u32 { v / d.raw() });
probe!(narrow_write(raw: u32, out: &mut Pct) -> bool {
    match Pct::try_make(raw) { Ok(p) => { *out = p; true } Err(_) => false }
});
probe!(narrow_write_signed(raw: i64, out: &mut Off) -> bool {
    match Off::try_make(raw) { Ok(p) => { *out = p; true } Err(_) => false }
});
probe!(narrow_read_signed(o: &Off) -> i64 { o.raw() * 3 });
probe!(narrow_write_far(raw: u32, out: &mut Far) -> bool {
    match Far::try_make(raw) { Ok(p) => { *out = p; true } Err(_) => false }
});
probe!(narrow_far_lt(a: Far, b: Far) -> bool { a.raw() < b.raw() });
probe!(narrow_halve(p: Pct) -> u32 {
    match Pct::try_make(p.raw() / 2) { Ok(h) => h.raw(), Err(_) => 0 }
});
probe!(narrow_proven_sum(a: Score, b: Score) -> i32 { (a + b).raw() });
probe!(narrow_add(a: Pct, b: Pct) -> u32 { (a + b).raw() });
probe!(narrow_opt(raw: u32) -> Option<Pct> { Pct::try_make(raw).ok() });
probe!(narrow_sum_slice(p: &[Pct]) -> u32 { p.iter().map(|it| it.raw()).sum() });
probe!(int_a_add(a: A, b: A) -> i32 { (a + b).raw() });
probe!(int_a_sub(a: A, b: A) -> i32 { (a - b).raw() });
probe!(int_a_mul(a: A, b: A) -> i32 { (a * b).raw() });
probe!(int_a_checked_half(a: A, b: A) -> i32 {
    match a.checked_add(b) { Some(s) => s.raw() / 2, None => -1 }
});
probe!(int_b_mul(a: B, b: B) -> i32 { (a * b).raw() });
probe!(int_b_sub_quarter(a: B, b: B) -> i32 { (a - b).raw() / 4 });
probe!(int_c_mul(a: C, b: C) -> u64 { (a * b).raw() });
probe!(int_c_add(a: C, b: C) -> u64 { (a + b).raw() });
probe!(int_d_add(a: D, b: D) -> u32 { (a + b).raw() });
probe!(int_e_mul(a: E, b: E) -> u32 { (a * b).raw() });
probe!(int_f_add(a: F, b: F) -> u16 { (a + b).raw() });
probe!(int_f_mul(a: F, b: F) -> u16 { (a * b).raw() });
probe!(int_a_fold(xs: &[A]) -> i32 {
    let mut acc = A::try_make(1).unwrap();
    for x in xs {
        acc = A::try_make((acc.raw() + x.raw()) % 1000 + 1).unwrap();
    }
    acc.raw()
});
probe!(int_b_grows(a: B, b: B) -> bool { (a + b).raw() > a.raw() });
probe!(int_a_grows(a: A, b: A) -> bool { (a * b).raw() >= a.raw() });

fn main() {
    use core::mem::size_of;
    println!("Option<Pct> (..=200 on u32) {}", size_of::<Option<Pct>>());
    println!("Option<Off> (-100..=100 on i64) {}", size_of::<Option<Off>>());
    println!("Option<Far> (1000..=1100 on u32) {}", size_of::<Option<Far>>());
}
"""


def manifest(
    name: str,
    typekin: Path,
) -> str:
    return f"""[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
typekin = {{ path = "{typekin / 'typekin'}" }}

[profile.release]
codegen-units = 1
"""


def build(
    work: Path,
    side: str,
    typekin: Path,
    opt_level: str,
) -> tuple[dict[str, list[str]], str]:
    """The probes' instructions and the binary's output for `side`."""
    crate = work / side
    if crate.exists():
        shutil.rmtree(crate)
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text(manifest(f"storage_asm_{side}", typekin))
    (crate / "src" / "main.rs").write_text(SOURCE)
    target = work / f"target_{side}"
    env = dict(
        os.environ,
        CARGO_PROFILE_RELEASE_OPT_LEVEL=opt_level,
        TYPEKIN_TEST_FLAGS="unsafe__always_required",
    )
    common = ["--offline", "--quiet", "--manifest-path", str(crate / "Cargo.toml")]
    subprocess.run(
        ["cargo", "+nightly", "rustc", "--release", *common, "--target-dir",
         str(target), "--", "--emit", "asm"],
        check=True,
        env=env,
    )
    sizes = subprocess.run(
        ["cargo", "+nightly", "run", "--release", *common, "--target-dir",
         str(target)],
        check=True,
        env=env,
        capture_output=True,
        text=True,
    ).stdout
    asm = max(target.glob("release/**/*.s"), key=lambda it: it.stat().st_mtime)
    return probes(asm), sizes


def probes(asm: Path) -> dict[str, list[str]]:
    """Each probe's instructions, local labels normalized."""
    found: dict[str, list[str]] = {}
    current = None
    for line in asm.read_text().splitlines():
        start = re.match(r"^((?:narrow|int)_\w+):", line)
        if start:
            current = start.group(1)
            found[current] = []
            continue
        if current is None:
            continue
        text = line.strip()
        if line.startswith(".Lfunc_end") or text.startswith(".size"):
            current = None
            continue
        if not text or text.startswith((".cfi", ".p2align", "#")):
            continue
        text = re.sub(r"_RNvCs\w+?_\d+storage_asm_(before|after)", "CRATE", text)
        found[current].append(re.sub(r"\.L\w+", "L", text))
    return found


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--before", type=Path, required=True)
    parser.add_argument("--after", type=Path, default=ROOT)
    parser.add_argument("--label", default="current")
    parser.add_argument("--opt-levels", nargs="+", default=["1", "2", "3", "s", "z"])
    args = parser.parse_args()
    work = ROOT / "target" / "storage_asm" / args.label
    print("| probe | opt-level | before | after | identical |")
    print("| --- | --- | --- | --- | --- |")
    sizes = {}
    for level in args.opt_levels:
        before, sizes["before"] = build(work, "before", args.before.resolve(), level)
        after, sizes["after"] = build(work, "after", args.after.resolve(), level)
        for name in sorted(before):
            same = "yes" if before[name] == after.get(name) else "no"
            print(
                f"| `{name}` | {level} | {len(before[name])} | "
                f"{len(after.get(name, []))} | {same} |",
                flush=True,
            )
    for side, text in sizes.items():
        print(f"\nsize_of, {side}:\n{text.strip()}")


if __name__ == "__main__":
    main()
