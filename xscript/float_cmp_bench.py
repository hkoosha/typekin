#!/usr/bin/env python3
"""Compare NaN-free float Ord with an equality guard followed by total_cmp.

    python3 xscript/float_cmp_bench.py
    python3 xscript/float_cmp_bench.py --asm --levels 3 --diff

The assembly probe's raw column is the guarded alternative; wrapped is the
actual typekin Ord. Runtime medians measure scalar throughput on this host,
not sorting or input generation. Both strategies see identical valid inputs.
"""

import subprocess
import sys
from pathlib import Path

import scratch_crate
from asm_probe import PROFILE

SOURCE = """
use std::cmp::Ordering;
use std::hint::black_box;
use std::time::Instant;

#[typekin::ieee_float(domain = !is_nan)]
pub struct Single(f32);

#[typekin::ieee_float(domain = !is_nan)]
pub struct Double(f64);

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_f32(a: Single, b: Single) -> Ordering {
    let (a, b) = (a.raw(), b.raw());
    if a == b { Ordering::Equal } else { a.total_cmp(&b) }
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_f32(a: Single, b: Single) -> Ordering {
    a.cmp(&b)
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_f64(a: Double, b: Double) -> Ordering {
    let (a, b) = (a.raw(), b.raw());
    if a == b { Ordering::Equal } else { a.total_cmp(&b) }
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_f64(a: Double, b: Double) -> Ordering {
    a.cmp(&b)
}

fn sample<T: Copy>(pairs: &[(T, T)], compare: impl Fn(T, T) -> Ordering) -> f64 {
    const REPEATS: usize = 32;
    let start = Instant::now();
    for _ in 0..REPEATS {
        let mut sum = 0_i32;
        for &(a, b) in black_box(pairs) {
            sum += compare(a, b) as i32;
        }
        black_box(sum);
    }
    start.elapsed().as_nanos() as f64 / (pairs.len() * REPEATS) as f64
}

fn bench<T: Copy>(width: &str, make: impl Fn(f64) -> T,
                  guarded: impl Fn(T, T) -> Ordering, current: impl Fn(T, T) -> Ordering) {
    for distribution in ["random", "90% equal", "signed zeros"] {
        let mut state = 0x1729_4a3b_651d_7f83_u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let pairs: Vec<_> = (0..32768).map(|_| {
            let a = next() as i64 as f64;
            let b = next() as i64 as f64;
            let (a, b) = match distribution {
                "90% equal" if next() % 10 != 0 => (a, a),
                "signed zeros" if a < 0.0 => (-0.0, 0.0),
                "signed zeros" => (0.0, -0.0),
                _ => (a, b),
            };
            (make(a), make(b))
        }).collect();
        for &(a, b) in &pairs {
            assert_eq!(guarded(a, b), current(a, b));
        }
        let mut raw = [0.0; 9];
        let mut wrapped = [0.0; 9];
        for i in 0..raw.len() {
            if i % 2 == 0 {
                raw[i] = sample(&pairs, &guarded);
                wrapped[i] = sample(&pairs, &current);
            } else {
                wrapped[i] = sample(&pairs, &current);
                raw[i] = sample(&pairs, &guarded);
            }
        }
        raw.sort_unstable_by(f64::total_cmp);
        wrapped.sort_unstable_by(f64::total_cmp);
        println!("{width} {distribution:<14} {:>10.3} {:>10.3}", wrapped[4], raw[4]);
    }
}

fn main() {
    println!("median ns/comparison (including out-of-line call)");
    println!("type distribution      current    guarded");
    bench("f32", |x| Single::try_make(x as f32).unwrap(), raw_f32, wrapped_f32);
    bench("f64", |x| Double::try_make(x).unwrap(), raw_f64, wrapped_f64);
}
"""

if __name__ == "__main__":
    if sys.argv[1:2] == ["--asm"]:
        probe = Path(__file__).with_name("asm_probe.py")
        command = [sys.executable, str(probe), "-", *sys.argv[2:]]
        sys.exit(subprocess.run(command, input=SOURCE, text=True).returncode)
    if len(sys.argv) != 1:
        sys.exit(__doc__)
    directory = scratch_crate.write("float_cmp_bench", SOURCE, profile=PROFILE)
    sys.exit(scratch_crate.cargo(directory, "run", "--release", capture=False).returncode)
