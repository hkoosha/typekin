//! The comparisons that `README.md` beside this file measures. `bench.py`
//! builds this file against `typekin-proof` and formats what it prints: one
//! `group  input  variant  nanoseconds` line per measurement.

use std::hint::black_box;
use std::time::Instant;

use typekin_proof::internal::text_within::same;

/// `same` as it was: it leaves at the first difference.
#[inline(always)]
const fn early_exit(
    lhs: &str,
    rhs: &str,
) -> bool {
    let (lhs, rhs) = (lhs.as_bytes(), rhs.as_bytes());
    if lhs.len() != rhs.len() {
        return false;
    }
    let mut index = 0;
    while index < lhs.len() {
        if lhs[index] != rhs[index] {
            return false;
        }
        index += 1;
    }
    return true;
}

/// Whether a value is one of the texts, by each variant. Every function is a
/// symbol of its own, so that `bench.py` can count its instructions.
macro_rules! variants {
    ($early:ident, $same:ident, $bytes:ident, $eq:ident;
     $($pattern:pat => $text:expr);+) => {
        #[unsafe(no_mangle)]
        #[inline(never)]
        pub fn $early(value: &str) -> bool {
            return $(early_exit(value, $text))||+;
        }

        #[unsafe(no_mangle)]
        #[inline(never)]
        pub fn $same(value: &str) -> bool {
            return $(same(value, $text))||+;
        }

        #[unsafe(no_mangle)]
        #[inline(never)]
        pub fn $bytes(value: &str) -> bool {
            return matches!(value.as_bytes(), $($pattern)|+);
        }

        #[unsafe(no_mangle)]
        #[inline(never)]
        pub fn $eq(value: &str) -> bool {
            return $(value == $text)||+;
        }
    };
}

variants! {
    short_early_exit, short_same, short_bytes, short_eq;
    b"draft" => "draft";
    b"published" => "published";
    b"published-new" => "published-new";
    b"archive" => "archive";
    b"-" => "-"
}

variants! {
    long_early_exit, long_same, long_bytes, long_eq;
    b"application/vnd.openxmlformats-officedocument" => "application/vnd.openxmlformats-officedocument";
    b"application/vnd.oasis.opendocument.spreadsheet" => "application/vnd.oasis.opendocument.spreadsheet"
}

/// `N` ASCII letters.
const fn letters<const N: usize>() -> [u8; N] {
    let mut letters = [0; N];
    let mut index = 0;
    while index < N {
        letters[index] = b'a' + (index * 7 % 26) as u8;
        index += 1;
    }
    return letters;
}

/// One text of each length.
macro_rules! lengths {
    ($($length:literal $early:ident $same:ident $bytes:ident $eq:ident),+) => {
        $(
            mod $same {
                pub const BYTES: &[u8] = &super::letters::<$length>();
                pub const TEXT: &str = match core::str::from_utf8(BYTES) {
                    Ok(it) => it,
                    Err(_) => panic!("ASCII letters"),
                };
            }

            variants! {
                $early, $same, $bytes, $eq;
                $same::BYTES => $same::TEXT
            }
        )+

        fn lengths() {
            $(
                let equal = $same::TEXT.to_string();
                let mut last = equal.clone();
                last.replace_range($length - 1.., "#");
                let mut first = equal.clone();
                first.replace_range(..1, "#");
                let variants = [$early, $same, $bytes, $eq];
                let input = concat!($length, " bytes");
                report("equal", input, variants, &[equal]);
                report("last byte differs", input, variants, &[last]);
                report("first byte differs", input, variants, &[first]);
            )+
        }
    };
}

lengths! {
    16 early_exit_16 same_16 bytes_16 eq_16,
    32 early_exit_32 same_32 bytes_32 eq_32,
    45 early_exit_45 same_45 bytes_45 eq_45,
    64 early_exit_64 same_64 bytes_64 eq_64,
    128 early_exit_128 same_128 bytes_128 eq_128,
    256 early_exit_256 same_256 bytes_256 eq_256
}

// `same` has to work in constants, the reason it is not `==`.
const _: () = {
    assert!(same("draft", "draft") && same("", "") && same("é", "é"));
    assert!(!same("draft", "drafT") && !same("draft", "drafts"));
};

/// Nanoseconds per call over `values`, the best of several rounds.
fn time(
    check: fn(&str) -> bool,
    values: &[String],
) -> f64 {
    const ROUNDS: usize = 15;
    const CALLS: usize = 1_000_000;
    let passes = CALLS / values.len();
    let mut best = f64::MAX;
    for _ in 0..ROUNDS {
        let start = Instant::now();
        for _ in 0..passes {
            for value in values {
                black_box(check(black_box(value)));
            }
        }
        best = best.min(start.elapsed().as_secs_f64());
    }
    return best / (passes * values.len()) as f64 * 1e9;
}

fn report(
    group: &str,
    input: &str,
    variants: [fn(&str) -> bool; 4],
    values: &[String],
) {
    let names = [
        "early_exit",
        "same",
        "bytes",
        "eq",
    ];
    for (name, check) in names.into_iter().zip(variants) {
        println!("{group}\t{input}\t{name}\t{}", time(check, values));
    }
}

fn main() {
    let short = [
        "draft",
        "published",
        "published-new",
        "archive",
        "-",
        "publishes",
        "published-old",
        "drafs",
        "x",
        "",
    ];
    let long = [
        "application/vnd.openxmlformats-officedocument",
        "application/vnd.oasis.opendocument.spreadsheet",
        "application/vnd.openxmlformats-officedocumenx",
        "application/json",
    ];
    report(
        "lists",
        "5 short texts",
        [
            short_early_exit,
            short_same,
            short_bytes,
            short_eq,
        ],
        &short.map(String::from),
    );
    report(
        "lists",
        "2 long texts",
        [
            long_early_exit,
            long_same,
            long_bytes,
            long_eq,
        ],
        &long.map(String::from),
    );
    lengths();
}
