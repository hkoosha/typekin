//! The callers of `hot::rescale` that `inline.py` measures: a `Rescale` friend's
//! conversion, from and onto spans of each size.

#![allow(unexpected_cfgs)]

#[path = "../hot_inline.rs"]
mod hot_inline;

use hot_inline::{
    numbers,
    time,
};
use typekin_proof::v1::internal::hot::{
    self,
    Round,
    Scale,
};

/// `hot::rescale` inlined as it is, or through a call.
#[cfg_attr(inlined, inline(always))]
#[cfg_attr(called, inline(never))]
fn measured(
    value: u128,
    source: Scale,
    target: Scale,
    signed: bool,
    round: Round,
) -> u128 {
    return hot::rescale(value, source, target, signed, round);
}

macro_rules! conversions {
    ($($symbol:ident: $source:ty => $target:ty,
        ($from:expr, $from_span:expr), ($onto:expr, $onto_span:expr), $signed:literal;)+) => {$(
        #[unsafe(no_mangle)]
        #[inline(never)]
        pub fn $symbol(value: $source) -> $target {
            const FROM: Scale = Scale { least: $from, span: $from_span };
            const ONTO: Scale = Scale { least: $onto, span: $onto_span };
            let value = value as u128;
            return measured(value, FROM, ONTO, $signed, Round::HalfAway) as $target;
        }
    )+};
}

const HALF: u128 = u128::MAX / 2;

conversions! {
    u8_to_u16: u8 => u16, (1, 99), (0, 1000), false;
    i16_to_i8: i16 => i8, (-1000_i128 as u128, 2000), (-50_i128 as u128, 100), true;
    u64_to_u64: u64 => u64, (0, u64::MAX as u128), (0, 1_000_000_007), false;
    u8_to_u128: u8 => u128, (1, 99), (0, HALF), false;
    u128_to_u8: u128 => u8, (0, HALF), (0, 100), false;
    u128_to_u128: u128 => u128, (0, HALF), (5, u128::MAX / 3), false;
}

fn main() {
    let numbers = numbers();
    let small: Vec<_> = numbers.iter().map(|it| (1 + it % 100) as u8).collect();
    let signed: Vec<_> =
        numbers.iter().map(|it| (it % 2001) as i16 - 1000).collect();
    let words: Vec<_> = numbers.iter().map(|it| *it as u64).collect();
    let wide: Vec<_> = numbers.iter().map(|it| it & HALF).collect();
    time("`u8` to `u16`", "u8_to_u16", u8_to_u16, &small);
    time("`i16` to `i8`", "i16_to_i8", i16_to_i8, &signed);
    time("`u64` to `u64`", "u64_to_u64", u64_to_u64, &words);
    time("`u8` to `u128`", "u8_to_u128", u8_to_u128, &small);
    time("`u128` to `u8`", "u128_to_u8", u128_to_u8, &wide);
    time("`u128` to `u128`", "u128_to_u128", u128_to_u128, &wide);
}
