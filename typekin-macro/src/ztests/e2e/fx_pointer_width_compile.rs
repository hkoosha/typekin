use std::process::Command;
use std::sync::LazyLock;

use crate::*;

pub(crate) const TARGET: &str = "wasm32-unknown-unknown";

/// Fails instead of skipping: a missing target must not pass.
pub(crate) fn assert_target_installed() {
    let toolchain = nightly_toolchain();
    let output = Command::new("rustup")
        .arg(&toolchain)
        .args([
            "target",
            "list",
            "--installed",
        ])
        .output()
        .expect("cannot run rustup");
    let installed = String::from_utf8_lossy(&output.stdout);
    assert!(
        installed.lines().any(|it| it.trim() == TARGET),
        "{TARGET} is not installed; run `rustup {toolchain} target add {TARGET}`"
    );
}

// -------------------------------------------------------------------------
// Accepted

pub(crate) const ACCEPTED: Fixture = Fixture {
    name: "wasm32_accepted",
    toolchain: Toolchain::Nightly,
    target: Some(TARGET),
    // `alloc` for `text(std = false)` (`TEXT_LEN_ABOVE_USIZE`), after the
    // inner doc comments of `absent.rs`.
    header: concat!(
        "#![no_std]\n",
        include_str!("machinery/absent.rs"),
        "\nextern crate alloc;\n",
    ),
    features: &["facet"],
    dependencies: "",
};

pub(crate) static ACCEPTED_CHECKED: LazyLock<Checked> = LazyLock::new(|| {
    assert_target_installed();
    return check(
        &ACCEPTED,
        &cases(&[
            &U64_TO_USIZE_CHECKED,
            &U32_TO_ISIZE_CHECKED,
            &U32_TO_USIZE_INFALLIBLE,
            &USIZE_NO_FIFTH_BYTE,
            &USIZE_FOURTH_BYTE,
            &U64_NO_USIZE_METHOD,
            &U64_NO_USIZE_TRAIT,
            &EXPLICIT_U64_FRIEND,
            &BITFLAG_NO_FIFTH_BYTE,
            &BITFLAG_U32_CONVERSION,
            &WITHIN_USIZE_INTO_U32,
            &USIZE_NICHE_ENCODING,
            &TEXT_LEN_ABOVE_USIZE,
        ]),
    );
});

// -------------------------------------------------------------------------
// Accepted with the facet crate: its conversions and integer defaults at 32 bits,
// evaluated in constants (`facet_nightly`, `konst = nightly`).

pub(crate) const FACET_ACCEPTED: Fixture = Fixture {
    name: "wasm32_facet_accepted",
    toolchain: Toolchain::Nightly,
    target: Some(TARGET),
    header: concat!(
        "
#![no_std]
#![feature(const_clone)]
#![feature(const_cmp)]
#![feature(const_convert)]
#![feature(const_destruct)]
#![feature(const_ops)]
#![feature(const_trait_impl)]
#![feature(const_unsigned_bigint_helpers)]
#![feature(derive_const)]
",
        include_str!("machinery/absent.rs"),
    ),
    features: &["facet_nightly"],
    dependencies: "",
};

pub(crate) static FACET_ACCEPTED_CHECKED: LazyLock<Checked> =
    LazyLock::new(|| {
        assert_target_installed();
        return check(
            &FACET_ACCEPTED,
            &cases(&[
                &FACET_USIZE_AT_32_BITS,
                &FACET_WORD_AT_32_BITS,
            ]),
        );
    });

pub(crate) const FACET_USIZE_AT_32_BITS: Case = Case {
    name: "wasm32_facet_conversions_and_defaults_follow_the_pointer_width",
    source: r#"
use typekin::proof::IntKin;
use typekin::facet::prelude::*;

#[typekin::integral(konst = nightly, with = external)]
struct Wide(u64);

#[typekin::integral(konst = nightly, with = external)]
struct Size(usize);

#[typekin::integral(domain = 1..=4_294_967_296, konst = nightly, with = external)]
struct Capacity(usize);

const _: () = assert!(Capacity::DOMAIN.min().unwrap().raw() == 1);
const _: () = assert!(Capacity::DOMAIN.max().unwrap().raw() == usize::MAX);

const fn wide(raw: u64) -> Wide {
    return match Wide::try_make(raw) {
        Ok(value) => value,
        Err(_) => panic!("unvalidated value rejected"),
    };
}

const fn size(raw: usize) -> Size {
    return match Size::try_make(raw) {
        Ok(value) => value,
        Err(_) => panic!("unvalidated value rejected"),
    };
}

fn no_lossless_usize() {
    assert_no_method!(Wide, into_usize);
    assert_not_impl!(Wide: IntoUsize);
}

const _: () = match wide(1u64 << 32).try_into_usize() {
    Err(()) => (),
    Ok(_) => panic!("u64 overflow accepted"),
};
const _: () = match wide(u32::MAX as u64).try_into_usize() {
    Ok(value) if value == u32::MAX as usize => (),
    _ => panic!("representable u64 rejected"),
};
const _: () = assert!(Size::BITS == 32);
const _: () = assert!(size(usize::MAX).checked_add(size(1)).is_none());
const _: () = assert!(size(1 << 31).leading_zeros() == 0);
"#,
};

pub(crate) const FACET_WORD_AT_32_BITS: Case = Case {
    name: "wasm32_const_word_friends_and_pointer_conversions",
    source: r#"
use typekin::facet::prelude::*;

#[typekin::integral(konst = nightly, with = external)]
struct Word(u32);

#[typekin::integral(konst = nightly, with = external)]
struct SignedWord(i32);

#[typekin::limit(domain = ..=2_147_483_647, konst = nightly, with = external)]
struct Index(u64);

const _: () = assert!(<Index as typekin::proof::IntKin>::DOMAIN.max().unwrap().into_isize() == isize::MAX);
const _: () = assert!(<Index as typekin::proof::IntKin>::DOMAIN.max().unwrap().into_usize() == i32::MAX as usize);

fn no_lossless_isize() {
    assert_no_method!(Word, into_isize);
    assert_not_impl!(Word: IntoIsize);
}

const _: () = assert!(Word::of(usize::MAX).raw() == u32::MAX);
const _: () = match Word::try_of(usize::MAX) {
    Ok(value) => assert!(value.raw() == u32::MAX),
    Err(_) => panic!("implicit usize friend rejected"),
};
const _: () = assert!(Word::make(u32::MAX).into_usize() == usize::MAX);
const _: () = assert!(SignedWord::make(i32::MIN).into_isize() == isize::MIN);
"#,
};

pub(crate) const U64_TO_USIZE_CHECKED: Case = Case {
    name: "wasm32_u64_to_usize_checked_conversion_rejects_truncation",
    source: r#"
#[typekin::integral(konst = stable_1_97)]
struct Wide(u64);

const fn wide(raw: u64) -> Wide {
    return match Wide::try_make(raw) {
        Ok(value) => value,
        Err(_) => panic!("unvalidated value rejected"),
    };
}

const _: () = match wide(1u64 << 32).try_into_usize() {
    Err(()) => (),
    Ok(_) => panic!("u64 overflow accepted"),
};
const _: () = match wide(u32::MAX as u64).try_into_usize() {
    Ok(value) if value == u32::MAX as usize => (),
    _ => panic!("representable u64 rejected"),
};

fn checked_trait(value: Wide) -> Result<usize, ()> {
    return value.try_into();
}
"#,
};

pub(crate) const U32_TO_ISIZE_CHECKED: Case = Case {
    name: "wasm32_u32_to_isize_rejects_values_above_the_signed_maximum",
    source: r#"
#[typekin::integral(konst = stable_1_97)]
struct Number(u32);

const fn number(raw: u32) -> Number {
    return match Number::try_make(raw) {
        Ok(value) => value,
        Err(_) => panic!("unvalidated value rejected"),
    };
}

const _: () = match number(u32::MAX).try_into_isize() {
    Err(()) => (),
    Ok(_) => panic!("u32 overflow accepted"),
};
const _: () = match number(i32::MAX as u32).try_into_isize() {
    Ok(value) if value == isize::MAX => (),
    _ => panic!("representable u32 rejected"),
};

fn checked_trait(value: Number) -> Result<isize, ()> {
    return value.try_into();
}
"#,
};

pub(crate) const U32_TO_USIZE_INFALLIBLE: Case = Case {
    name: "wasm32_u32_to_usize_remains_infallible",
    source: r#"
#[typekin::integral(konst = stable_1_97)]
struct Number(u32);

const MAX: Number = match Number::try_make(u32::MAX) {
    Ok(value) => value,
    Err(_) => panic!("unvalidated value rejected"),
};

const _: () = assert!(MAX.into_usize() == usize::MAX);

fn infallible_trait(value: Number) -> usize {
    return value.into();
}

fn implicit_friend(raw: usize) -> Number {
    return Number::of(raw);
}

fn reporting_friend(raw: usize) -> Result<Number, u32> {
    return Number::try_of(raw);
}
"#,
};

pub(crate) const USIZE_NO_FIFTH_BYTE: Case = Case {
    name: "wasm32_usize_has_no_fifth_byte_accessor",
    source: r#"
#[typekin::integral(konst = none)]
struct Pointer(usize);

fn absent() {
    assert_no_method!(Pointer, byte4);
}
"#,
};

pub(crate) const USIZE_FOURTH_BYTE: Case = Case {
    name: "wasm32_usize_keeps_the_fourth_byte_accessor",
    source: r#"
#[typekin::integral(konst = stable_1_97)]
struct Pointer(usize);

const POINTER: Pointer = match Pointer::try_make(0x1234_5678) {
    Ok(value) => value,
    Err(_) => panic!("unvalidated value rejected"),
};

const _: () = assert!(POINTER.byte3() == 0x12);
"#,
};

pub(crate) const U64_NO_USIZE_METHOD: Case = Case {
    name: "wasm32_u64_has_no_infallible_usize_method",
    source: r#"
#[typekin::integral(konst = none)]
struct Wide(u64);

fn absent() {
    assert_no_method!(Wide, into_usize);
}
"#,
};

pub(crate) const U64_NO_USIZE_TRAIT: Case = Case {
    name: "wasm32_u64_has_no_infallible_usize_trait",
    source: r#"
#[typekin::integral(konst = none)]
struct Wide(u64);

fn absent() {
    assert_not_impl!(Wide: Into<usize>);
}
"#,
};

pub(crate) const EXPLICIT_U64_FRIEND: Case = Case {
    name: "wasm32_explicit_u64_friend_is_retained",
    source: r#"
#[typekin::integral(konst = none, friend = _(u64) -> Make)]
struct Pointer(usize);

fn explicit() -> usize {
    return Pointer::of(23u64).raw();
}
"#,
};

pub(crate) const BITFLAG_NO_FIFTH_BYTE: Case = Case {
    name: "wasm32_bitflag_nested_usize_has_no_fifth_byte_accessor",
    source: r#"
#[typekin::bitflag(repr = usize, konst = none)]
enum Flag {
    One = 1,
}

fn absent() {
    assert_no_method!(FlagValue, byte4);
}
"#,
};

pub(crate) const BITFLAG_U32_CONVERSION: Case = Case {
    name: "wasm32_bitflag_nested_usize_has_infallible_u32_conversion",
    source: r#"
#[typekin::bitflag(repr = usize, konst = stable_1_97)]
enum Flag {
    One = 1,
}

const _: () = assert!(FlagValue::One.into_u32() == 1);

fn infallible_trait(value: FlagValue) -> u32 {
    return value.into();
}
"#,
};

/// A `usize` source fits `u32` at 32 bits; `test_compile_fail` rejects the
/// same edge on the 64-bit host.
pub(crate) const WITHIN_USIZE_INTO_U32: Case = Case {
    name: "wasm32_usize_source_is_within_u32",
    source: r#"
#[typekin::integral]
pub struct Index(usize);

#[typekin::integral(friend = _(Index) -> Within)]
pub struct Small(u32);

pub fn small(index: Index) -> Small {
    return Small::of(index);
}
"#,
};

/// Niche storage picks its encoding per pointer width: at 32 bits the
/// excluded `MAX` is stored as `!raw` (64 bits subtract `65_535`).
pub(crate) const USIZE_NICHE_ENCODING: Case = Case {
    name: "wasm32_usize_niche_storage_complements_at_32_bits",
    source: r#"
#[typekin::integral(
    domain = !{65_535, 4_294_967_295},
    storage = niche,
)]
pub struct Slot(usize);

const _: () = {
    let raw = 5;
    let slot = match Slot::try_make(raw) {
        Ok(it) => it,
        Err(_) => panic!("5 is in the domain"),
    };
    // SAFETY: `Slot` is a transparent `NonZeroUsize`.
    let stored = unsafe { ::core::mem::transmute::<Slot, usize>(slot) };
    assert!(stored == !raw, "32-bit niche storage stores !raw");
    assert!(slot.raw() == raw, "32-bit niche storage reads raw");
};
"#,
};

/// Text `len` bounds above a 32-bit `usize::MAX` compare as written: the
/// lengths compare as `u64`, so `..=4294967297` admits every text and
/// `4294967296..` none, and an unconstrained source implies the first.
pub(crate) const TEXT_LEN_ABOVE_USIZE: Case = Case {
    name: "wasm32_text_len_bounds_above_usize_compare_as_written",
    source: r#"
#[typekin::text(std = false)]
pub struct Plain(&'static str);

#[typekin::text(
    std = false,
    len = ..=4294967297,
    friend = typekin _(Plain) -> Make,
)]
pub struct Short(&'static str);

#[typekin::text(std = false, len = 4294967296..)]
pub struct Long(&'static str);

const _: () = assert!(Short::try_make("text").is_ok());
const _: () = assert!(Long::try_make("text").is_err());
use typekin::proof::TextKin;
const _: () = assert!(Short::DOMAIN.length().last == 4_294_967_297);
const _: () = assert!(Long::DOMAIN.length().start == 4_294_967_296);
const _: () = assert!(Plain::DOMAIN.length().last == u32::MAX as u64);

pub fn short(plain: Plain) -> Short {
    return Short::of(plain);
}
"#,
};

// -------------------------------------------------------------------------
// The facet crate grant requires the type's private token.

pub(crate) const REJECTED: Fixture = Fixture {
    name: "wasm32_rejected",
    toolchain: Toolchain::Nightly,
    target: Some(TARGET),
    header: "#![no_std]",
    features: &["facet"],
    dependencies: "",
};

pub(crate) static REJECTED_CHECKED: LazyLock<Checked> = LazyLock::new(|| {
    assert_target_installed();
    return check(
        &REJECTED,
        &rejections(&[
            &U64_NOT_AUTOMATIC_FRIEND,
            &BITFLAG_U64_NOT_AUTOMATIC_FRIEND,
        ]),
    );
});

pub(crate) const U64_NOT_AUTOMATIC_FRIEND: Rejection = Rejection {
    name: "wasm32_u64_is_not_an_automatic_usize_make_friend",
    expected: "the trait bound `__pointer::Pointer: Grant<(__pointer::_::Token, u64)>` is not satisfied",
    source: r#"
#[typekin::integral(konst = none)]
struct Pointer(usize);

fn invalid() {
    let _ = Pointer::of(1u64);
}
"#,
};

pub(crate) const BITFLAG_U64_NOT_AUTOMATIC_FRIEND: Rejection = Rejection {
    name: "wasm32_bitflag_nested_usize_has_no_automatic_u64_friend",
    expected: "the trait bound `FlagValue: Grant<(__flag::_::Token, u64)>` is not satisfied",
    source: r#"
#[typekin::bitflag(repr = usize, konst = none)]
enum Flag {
    One = 1,
}

fn invalid() {
    let _ = FlagValue::of(1u64);
}
"#,
};
