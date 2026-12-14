//! Rescaling and clamping: `_(Source) -> Rescale` maps the hull of the
//! source's domain linearly onto the target's, rounding half away from zero
//! (or as `round` says), without validation: both hulls are one interval,
//! proven by typekin at expansion (primitives) or by rustc at compile time
//! (typekin wrappers). Every wrapper whose domain is one interval also gets
//! `make_clamped` and, for integers, `from_f64_clamped`.

/// A colour channel, every `u8`.
#[typekin::integral(domain = ..=255, with = human_readable)]
pub struct Channel(u16);

#[typekin::integral(
    with = human_readable,
    domain = ..=100,
    friend = [
        _(Channel) -> Rescale,
        _(u64) -> Rescale,
    ],
)]
pub struct Percent(u8);

/// `round = floor`: only the greatest `u8` reaches 9.
#[typekin::integral(
    domain = ..=9,
    round = floor,
    friend = _(u8) -> Rescale,
    with = human_readable,
)]
pub struct Digit(u8);

#[typekin::float(domain = 0.0..=1.0, with = human_readable)]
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
