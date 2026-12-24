//! Bitflag operators under a nested function of the domain: the enum's `|` (enum
//! or value on the left) validates once, on the result, so it compiles to
//! hand-written code that calls the callback once on the combined bits. The
//! callback stays out of line and opaque (`black_box`), so every validation
//! is a call. The panicking probes take their caller's location
//! (`#[track_caller]`, so the Rust ABI). The code stays safe
//! (`unsafe_code = deny`) on primitive storage.

/// Rejects `Write` and `Exec` together.
#[inline(never)]
pub const fn grant_valid(bits: u8) -> bool {
    return core::hint::black_box(bits) & 0b110 != 0b110;
}

#[typekin::bitflag(
    repr = u8,
    unsafe_code = deny,
    integral = [domain = self::grant_valid(_)],
)]
pub enum Grant {
    Read = 0b001,
    Write = 0b010,
    Exec = 0b100,
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_flag_enum_union() -> u8 {
    let bits = 0b001 | 0b010;
    if !grant_valid(bits) {
        panic!("GrantValue: value rejected by grant_valid");
    }
    return bits;
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_flag_enum_union() -> u8 {
    return (Grant::Read | Grant::Write).bits();
}

/// One validation more, of the right-hand variant: the control that a second
/// call shows (the enum's `|` once validated both variants and the result).
#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_flag_enum_union_twice() -> u8 {
    if !grant_valid(0b010) {
        panic!("GrantValue: value rejected by grant_valid");
    }
    let bits = 0b001 | 0b010;
    if !grant_valid(bits) {
        panic!("GrantValue: value rejected by grant_valid");
    }
    return bits;
}

#[unsafe(no_mangle)]
#[inline(never)]
#[allow(
    clippy::unnecessary_literal_unwrap,
    reason = "the facet crate's fail uses Option::expect"
)]
#[track_caller]
pub fn raw_flag_value_union(lhs: u8) -> u8 {
    let bits = lhs | 0b100;
    if !grant_valid(bits) {
        // With the value on the left the facet crate's BitOrRhs finishes
        // through `fail`; the enum's own `|` above calls the inherent
        // `from_bits_retain` in both stable modes.
        if crate::WITH_FACET {
            match Option::<core::convert::Infallible>::None
                .expect("GrantValue: value rejected by grant_valid") {}
        }
        panic!("GrantValue: value rejected by grant_valid");
    }
    return bits;
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_flag_value_union(lhs: GrantValue) -> u8 {
    return (lhs | Grant::Exec).bits();
}

pub fn main() {
    let read = Grant::Read.into_value();
    assert_eq!(raw_flag_enum_union(), 0b011);
    assert_eq!(wrapped_flag_enum_union(), 0b011);
    assert_eq!(raw_flag_enum_union_twice(), 0b011);
    assert_eq!(raw_flag_value_union(0b001), 0b101);
    assert_eq!(wrapped_flag_value_union(read), 0b101);
}
