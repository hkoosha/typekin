//! The callers of `hot::same` that `inline.py` measures.

#![allow(unexpected_cfgs)]

#[path = "../hot_inline.rs"]
mod hot_inline;

use hot_inline::time;
use typekin_proof::v1::internal::hot;

/// `hot::same` inlined as it is, or through a call.
#[cfg_attr(inlined, inline(always))]
#[cfg_attr(called, inline(never))]
fn measured(
    lhs: &str,
    rhs: &str,
) -> bool {
    return hot::same(lhs, rhs);
}

/// A type's check of its list of texts.
macro_rules! lists {
    ($($symbol:ident: $($text:literal)|+;)+) => {$(
        #[unsafe(no_mangle)]
        #[inline(never)]
        pub fn $symbol(value: &'static str) -> bool {
            return $(measured(value, $text))||+;
        }
    )+};
}

lists! {
    one_short: "draft";
    five_short: "draft" | "published" | "published-new" | "archive" | "-";
    two_long: "application/vnd.openxmlformats-officedocument"
        | "application/vnd.oasis.opendocument.spreadsheet";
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
    time("1 short text", "one_short", one_short, &short);
    time("5 short texts", "five_short", five_short, &short);
    time("2 long texts", "two_long", two_long, &long);
}
