#!/usr/bin/env python3
"""`Rescale` conversions spread over a larger program, with the macro's output.
`README.md` beside this file holds the results.

    python3 xscript/benchmarks/hot_map/program.py
    python3 xscript/benchmarks/hot_map/program.py --levels 3 --uses 100

The program has 20 `Rescale` pairs, each converted in `--uses` functions of its
own, which it calls in random order. `inlined` is the code as the macro writes
it; `called` wraps the conversion of each pair in one function that is never
inlined; `none` is the same program without the conversions. All types have the
`unsafe` overlay.

It builds with cargo's release profile under `target/hot_map_program/`.
"""

import argparse
import re
import shutil
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
WORK = ROOT / "target" / "hot_map_program"
VARIANTS = {
    "none": "#[inline(always)]",
    "inlined": "#[inline(always)]",
    "called": "#[inline(never)]",
}
PAIRS = 20
RUNS = 3
# (source, target) by index, repeated.
KINDS = {
    "up to 64 bits": [
        ("u8", "u16"),
        ("u16", "u8"),
        ("i16", "i32"),
        ("u32", "u64"),
        ("u64", "u32"),
    ],
    "u128": [
        ("u8", "u128"),
        ("u128", "u8"),
        ("u64", "u128"),
        ("u128", "u128"),
    ],
}

MAIN = """
fn main() {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        return state;
    };
    let order: Vec<(u16, u64)> = (0..1 << 19)
        .map(|_| ((random() % SITES.len() as u64) as u16, random()))
        .collect();
    let mut best = f64::MAX;
    for _ in 0..15 {
        let start = std::time::Instant::now();
        let mut total = 0u64;
        for (site, seed) in &order {
            total = total.wrapping_add(SITES[*site as usize](*seed));
        }
        std::hint::black_box(total);
        best = best.min(start.elapsed().as_secs_f64());
    }
    println!("{}", best / order.len() as f64 * 1e9);
}
"""


def program(kind: str, uses: int, variant: str) -> str:
    """The source: the types, one function per use, and `MAIN`."""
    lines = []
    for pair in range(PAIRS):
        source, target = KINDS[kind][pair % len(KINDS[kind])]
        greatest = {"u8": 100 + pair, "u128": (1 << 120) + pair}.get(target, 9_000 + pair)
        lines.append(
            f"#[typekin::integral(domain = 0..={greatest}, overlay = unsafe, friend = Rescale for {source})]\n"
            f"pub struct Target{pair}({target});\n\n"
            f"{VARIANTS[variant]}\nfn convert_{pair}(value: {source}) -> {target} {{\n"
            f"    return Target{pair}::rescale(value).raw();\n}}"
        )
        for use in range(uses):
            number = pair * uses + use
            value = f"(seed ^ {number * 2_654_435_761 % 2**32})"
            if source == "u128":
                value = f"({value} as u128).wrapping_mul(0x2360_ED05_1FC6_5DA4_4385_DF64_9FCC_F645)"
            value = f"{value} as {source}"
            if variant != "none":
                value = f"convert_{pair}({value})"
            lines.append(
                f"#[inline(never)]\nfn site_{number}(seed: u64) -> u64 {{\n"
                f"    return (({value}) as u64).wrapping_add({number});\n}}"
            )
    sites = ", ".join(f"site_{it}" for it in range(PAIRS * uses))
    lines.append(f"static SITES: &[fn(u64) -> u64] = &[{sites}];")
    return "#![allow(dead_code, unused_parens, clippy::all)]\n" + "\n".join(lines) + MAIN


def build(variant: str, source: str, level: str, toolchain: str) -> tuple[Path, int]:
    """The program and the size of its machine code in bytes."""
    crate = WORK / variant / "program"
    (crate / "src").mkdir(parents=True, exist_ok=True)
    (crate / "src/main.rs").write_text(source)
    shutil.copy2(ROOT / "Cargo.lock", crate / "Cargo.lock")
    (crate / "Cargo.toml").write_text(
        '[package]\nname = "program"\nversion = "0.0.0"\nedition = "2024"\n\n'
        "[workspace]\n\n[dependencies]\n"
        f'typekin = {{ path = "{ROOT / "typekin"}" }}\n\n'
        f"[profile.release]\nopt-level = {level if level.isdigit() else repr(level)}\n"
    )
    command = ["cargo", f"+{toolchain}", "build", "--release", "--offline", "--quiet"]
    subprocess.run(command, check=True, cwd=crate)
    executable = crate / "target/release/program"
    sizes = subprocess.run(
        ["size", "-A", executable], check=True, capture_output=True, text=True
    ).stdout
    text = re.search(r"^\.text\s+(\d+)", sizes, re.M)
    assert text is not None
    return executable, int(text[1])


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--toolchain", default="stable")
    parser.add_argument("--levels", nargs="+", default=["3", "s"])
    parser.add_argument("--uses", nargs="+", type=int, default=[1, 10, 100])
    arguments = parser.parse_args()
    toolchain = arguments.toolchain
    compared = [it for it in VARIANTS if it != "none"]
    for level in arguments.levels:
        print(f"\n### `opt-level = {level}`\n")
        print("| Conversions | Uses of each | ns, none | ", end="")
        print(" | ".join(f"ns, `{it}`" for it in compared), end=" | ")
        print(" | ".join(f"KiB, `{it}`" for it in compared) + " |")
        print("| --- " * (3 + 2 * len(compared)) + "|")
        for kind in KINDS:
            for uses in arguments.uses:
                with ThreadPoolExecutor() as pool:
                    built = dict(
                        zip(
                            VARIANTS,
                            pool.map(
                                lambda it: build(
                                    it, program(kind, uses, it), level, toolchain
                                ),
                                VARIANTS,
                            ),
                        )
                    )
                times = dict.fromkeys(VARIANTS, float("inf"))
                for _ in range(RUNS):
                    for variant, (executable, _) in built.items():
                        output = subprocess.run(
                            [executable], check=True, capture_output=True, text=True
                        ).stdout
                        times[variant] = min(times[variant], float(output))
                cells = [f"{times[it]:.1f}" for it in VARIANTS]
                base = built["none"][1]
                cells += [f"{(built[it][1] - base) / 1024:.1f}" for it in compared]
                print(f"| {kind} | {uses} | " + " | ".join(cells) + " |", flush=True)


if __name__ == "__main__":
    main()
