//! What the cases of `xscript/benchmarks/hot_*/inline.rs` share.

use std::hint::black_box;
use std::time::Instant;

/// Prints `label  symbol  nanoseconds`: the time of a call of `case` over
/// `inputs`, the best of several rounds.
pub fn time<I: Copy, O>(
    label: &str,
    symbol: &str,
    case: fn(I) -> O,
    inputs: &[I],
) {
    const ROUNDS: usize = 15;
    const CALLS: usize = 400_000;
    let case = black_box(case);
    let passes = CALLS / inputs.len();
    let mut best = f64::MAX;
    for _ in 0..ROUNDS {
        let start = Instant::now();
        for _ in 0..passes {
            for input in inputs {
                black_box(case(black_box(*input)));
            }
        }
        best = best.min(start.elapsed().as_secs_f64());
    }
    let nanoseconds = best / (passes * inputs.len()) as f64 * 1e9;
    println!("{label}\t{symbol}\t{nanoseconds}");
}

/// Random numbers, the same in every run.
#[allow(dead_code)]
pub fn numbers() -> Vec<u128> {
    let mut state = 0x9E37_79B9_7F4A_7C15_u128;
    return (0..1024)
        .map(|_| {
            state = state
                .wrapping_mul(0x2360_ED05_1FC6_5DA4_4385_DF64_9FCC_F645)
                .wrapping_add(0x5851_F42D_4C95_7F2D_1405_7B7E_F767_814F);
            return state ^ (state >> 67);
        })
        .collect();
}
