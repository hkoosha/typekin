//! Rescaling and clamping: `Rescale for Source` maps the hull of the
//! source's domain linearly onto the target's, rounding half away from zero
//! (or as `round` says). Both domains must be single intervals.
//! The examples also show `make_clamped` and `from_f64_clamped`.

#![cfg_attr(
    feature = "nightly",
    feature(
        const_clone,
        const_cmp,
        const_convert,
        const_destruct,
        const_ops,
        const_trait_impl,
        const_unsigned_bigint_helpers,
        derive_const
    )
)]

/// A colour channel, every `u8`.
#[typekin::integral(domain = ..=255)]
pub struct Channel(u16);

#[typekin::integral(
    domain = ..=100,
    friend = [
        Rescale for Channel,
        Rescale for u64,
    ],
)]
pub struct Percent(u8);

/// `round = floor`: only the greatest `u8` reaches 9.
#[typekin::integral(
    domain = ..=9,
    round = floor,
    friend = Rescale for u8,
)]
pub struct Digit(u8);

#[typekin::ieee_float(domain = 0.0..=1.0)]
pub struct Unit(f64);

fn main() {
    let channel = Channel::try_make(128).unwrap();

    // `(128 * 100 + 127) / 255` by hand; here no `expect` and no overflow.
    let percent = Percent::rescale(channel);
    let wide = Percent::rescale(u64::MAX / 2);
    let digit = Digit::rescale(255u8);

    // The nearest valid value; `None` only for NaN.
    let clamped = Percent::make_clamped(250);
    let rounded = Percent::from_f64_clamped(42.5);
    let unit = Unit::make_clamped(-3.0);

    println!("{} {} {}", percent.raw(), wide.raw(), digit.raw());
    println!(
        "{} {:?} {}",
        clamped.raw(),
        rounded.map(Percent::raw),
        unit.raw()
    );
}
