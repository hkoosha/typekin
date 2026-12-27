//! The conversions that `bench.py` measures: a `Rescale` friend's, as the macro
//! writes it, and the same calculated in `u128`.

#![allow(dead_code)]

#[path = "../hot_inline.rs"]
mod hot_inline;

use std::hint::black_box;
use std::time::Instant;

use hot_inline::numbers;
use typekin::proof::internal::hot::{
    self,
    Round,
    Scale,
};

const ROUNDS: usize = 45;
const PASSES: usize = 100;

/// How `hot::rescale` calculated before, for spans that fit a `u64`: every
/// number is a `u128`.
#[inline(always)]
fn rescale_u128(
    value: u128,
    source: Scale,
    target: Scale,
    signed: bool,
) -> u128 {
    let offset = value.wrapping_sub(source.least);
    let product = offset.wrapping_mul(target.span);
    let (quotient, remainder) = (product / source.span, product % source.span);
    let rest = source.span.wrapping_sub(remainder);
    let below = target.least.wrapping_add(quotient);
    let up = match remainder != rest {
        true => remainder > rest,
        false => !signed || (below as i128) >= 0,
    };
    return match up {
        true => below.wrapping_add(1),
        false => below,
    };
}

#[cold]
#[inline(never)]
fn outside() -> ! {
    panic!("value outside the published domain");
}

/// One thing to time: a conversion used in one way.
struct Work {
    mode: &'static str,
    case: &'static str,
    variant: &'static str,
    calls: usize,
    best: f64,
    run: Box<dyn FnMut()>,
}

/// For each case: the source and its domain, and the target likewise.
macro_rules! cases {
    ($($case:ident:
        $source:ident [$($from:tt)+] => $target:ident [$($onto:tt)+];)+) => {
        $(mod $case {
            use std::ops::RangeInclusive;

            use super::*;

            const FROM: Scale = {
                let range: RangeInclusive<$source> = $($from)+;
                let least = *range.start() as u128;
                Scale {
                    least,
                    span: (*range.end() as u128).wrapping_sub(least),
                }
            };
            const ONTO: Scale = {
                let range: RangeInclusive<$target> = $($onto)+;
                let least = *range.start() as u128;
                Scale {
                    least,
                    span: (*range.end() as u128).wrapping_sub(least),
                }
            };
            const SIGNED: bool = <$target>::MIN != 0;

            /// Reads tell the compiler the range.
            #[typekin::integral(domain = $($from)+, unsafe_code = allow)]
            pub(super) struct Trusted($source);

            /// Conversions check the range.
            #[typekin::integral(domain = $($from)+, unsafe_code = deny)]
            pub(super) struct Checked($source);

            /// `deny`, because the enum storage of `allow` limits the result
            /// once more, which the `u128` variants don't.
            #[typekin::integral(
                domain = $($onto)+,
                unsafe_code = deny,
                friend = [Rescale for Trusted, Rescale for Checked],
            )]
            pub(super) struct Target($target);

            #[inline(always)]
            fn trusted_u128(value: Trusted) -> $target {
                return unknown_u128(value.raw());
            }

            #[inline(always)]
            fn trusted_exact(value: Trusted) -> $target {
                return Target::rescale(value).raw();
            }

            #[inline(always)]
            fn checked_u128(value: Checked) -> $target {
                let value = value.raw();
                if (value as u128).wrapping_sub(FROM.least) > FROM.span {
                    outside()
                }
                return unknown_u128(value);
            }

            #[inline(always)]
            fn checked_exact(value: Checked) -> $target {
                return Target::rescale(value).raw();
            }

            #[inline(always)]
            fn unknown_u128(value: $source) -> $target {
                let value = value as u128;
                return rescale_u128(value, FROM, ONTO, SIGNED) as $target;
            }

            #[inline(always)]
            fn unknown_exact(value: $source) -> $target {
                let value = value as u128;
                let round = Round::HalfAway;
                return hot::rescale(value, FROM, ONTO, SIGNED, round) as $target;
            }

            /// Random numbers of the domain, and those at its ends and around
            /// its middle.
            fn inputs() -> Vec<$source> {
                let span = FROM.span;
                let near = (0..256).flat_map(|it| {
                    return [it, span - it.min(span), span / 2 + it, span / 3 + it];
                });
                return numbers()
                    .into_iter()
                    .chain(near)
                    .map(|it| {
                        let offset = it % (span + 1);
                        return FROM.least.wrapping_add(offset) as $source;
                    })
                    .collect();
            }

            /// Every way gives the same result.
            pub(super) fn verify() {
                for value in inputs() {
                    let trusted = Trusted::try_make(value).unwrap();
                    let checked = Checked::try_make(value).unwrap();
                    let got = [
                        trusted_u128(trusted),
                        trusted_exact(trusted),
                        checked_u128(checked),
                        checked_exact(checked),
                        unknown_exact(value),
                    ];
                    let case = stringify!($case);
                    assert_eq!(got, [unknown_u128(value); 5], "{case}: {value}");
                }
            }

            pub(super) fn add(works: &mut Vec<Work>) {
                let case = stringify!($case);
                timed_trusted_u128::add(case, works);
                timed_trusted_exact::add(case, works);
                timed_checked_u128::add(case, works);
                timed_checked_exact::add(case, works);
                timed_unknown_u128::add(case, works);
                timed_unknown_exact::add(case, works);
            }

            timed! {
                timed_trusted_u128: trusted_u128(Trusted) -> $target,
                    |it| Trusted::try_make(it).unwrap();
                timed_trusted_exact: trusted_exact(Trusted) -> $target,
                    |it| Trusted::try_make(it).unwrap();
                timed_checked_u128: checked_u128(Checked) -> $target,
                    |it| Checked::try_make(it).unwrap();
                timed_checked_exact: checked_exact(Checked) -> $target,
                    |it| Checked::try_make(it).unwrap();
                timed_unknown_u128: unknown_u128($source) -> $target, |it| it;
                timed_unknown_exact: unknown_exact($source) -> $target, |it| it;
            }
        })+

        fn works() -> Vec<Work> {
            let mut works = Vec::new();
            $(
                $case::verify();
                $case::add(&mut works);
            )+
            return works;
        }
    };
}

/// The three ways to use a conversion. `bench.py` finds `call` in the assembly
/// by the names of its modules.
macro_rules! timed {
    ($($module:ident: $convert:ident($input:ty) -> $target:ty, $make:expr;)+) => {$(
        mod $module {
            use super::*;

            #[inline(never)]
            fn call(value: $input) -> $target {
                return $convert(value);
            }

            #[inline(never)]
            fn slice(
                from: &[$input],
                onto: &mut [$target],
            ) {
                for (onto, from) in onto.iter_mut().zip(from) {
                    *onto = $convert(*from);
                }
            }

            pub(super) fn add(
                case: &'static str,
                works: &mut Vec<Work>,
            ) {
                let from: Vec<$input> = inputs().into_iter().map($make).collect();
                let count = from.len();
                let mut work = |mode, run| {
                    works.push(Work {
                        mode,
                        case,
                        variant: stringify!($convert),
                        calls: count * PASSES,
                        best: f64::MAX,
                        run,
                    });
                };

                let values = from.clone();
                work("call", Box::new(move || {
                    let call = black_box(call as fn($input) -> $target);
                    for _ in 0..PASSES {
                        for value in &values {
                            black_box(call(black_box(*value)));
                        }
                    }
                }));

                let values = from.clone();
                work("chain", Box::new(move || {
                    let call = black_box(call as fn($input) -> $target);
                    let mut at = 0usize;
                    for index in 0usize..count * PASSES {
                        let result = call(values[at % values.len()]);
                        at = index.wrapping_add(result as usize);
                    }
                    black_box(at);
                }));

                let mut onto = vec![<$target>::MIN; count];
                work("slice", Box::new(move || {
                    for _ in 0..PASSES {
                        slice(black_box(&from), black_box(&mut onto));
                    }
                }));
            }
        }
    )+};
}

cases! {
    u8_to_u16: u8 [1..=100] => u16 [0..=1000];
    i16_to_i8: i16 [-1000..=1000] => i8 [-50..=50];
    i32_to_i32: i32 [-1_000_000_000..=1_000_000_000] => i32 [-1000..=1000];
    u32_to_u16: u32 [0..=3_000_000_000] => u16 [0..=1000];
    u64_to_u8: u64 [0..=1_000_000_000_039] => u8 [0..=100];
    u64_to_u64: u64 [0..=1_000_000_000_000_000_009] =>
        u64 [0..=1_000_000_007];
    usize_to_u8: usize [1..=usize::MAX] => u8 [0..=100];
}

/// Prints `mode  case  variant  nanoseconds` per conversion, the best of
/// several rounds. A round times everything once, so that a busy moment of the
/// computer does not hit all rounds of one variant.
fn main() {
    let mut works = works();
    for _ in 0..ROUNDS {
        for work in &mut works {
            let start = Instant::now();
            (work.run)();
            work.best = work.best.min(start.elapsed().as_secs_f64());
        }
    }
    for work in works {
        let nanoseconds = work.best / work.calls as f64 * 1e9;
        println!(
            "{}\t{}\t{}\t{nanoseconds}",
            work.mode, work.case, work.variant
        );
    }
}
