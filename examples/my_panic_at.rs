#[typekin::integral(
    konst = none,
    panic_at = nothing,
    domain = 1..=100,
)]
struct Percent(u8);

#[typekin::integral(konst = none, panic_at = nothing)]
struct Count(u8);

#[typekin::integral(
    konst = none,
    panic_at = nothing,
    domain = ..=1000,
    friend = _(Percent) -> Within,
)]
struct Permille(u16);

// `enforcement` decides who checks a failure that panics, beside `panic_at`
// deciding which failures panic. `invariant` (the default) checks validation
// in every build and leaves overflow to rustc; `strict` also checks overflow
// and `/ 0` first, in every build, with typekin's messages; `lax` validates
// panicking paths only with debug assertions, so in release a value can lie
// outside its domain.
#[typekin::integral(konst = none, enforcement = strict, domain = ..=100)]
struct Strict(u8);

#[typekin::integral(konst = none, enforcement = lax, domain = ..=100)]
struct Lax(u8);

fn main() {
    let ten = Percent::try_make(10).unwrap();
    let ninety = Percent::try_make(90).unwrap();
    assert_eq!((ten + ten).map(Percent::raw), Ok(20));
    // An invalid result reports its raw value.
    assert_eq!((ninety + ninety).map(Percent::raw), Err(Some(180)));

    // A result that does not exist reports none.
    let quotient = Count::make(1) / Count::make(0);
    assert_eq!(quotient.map(Count::raw), Err(None));
    let sum = Count::make(u8::MAX) + Count::make(1);
    assert_eq!(sum.map(Count::raw), Err(None));

    // A `Within` friend is proven valid at compile time, so `of` stays.
    assert_eq!(Permille::of(ten).raw(), 10);

    let strict = Strict::try_make(60).unwrap();
    let lax = Lax::try_make(60).unwrap();
    // `strict + strict` panics with typekin's message in every build;
    // `lax + lax` panics only with debug assertions and yields 120 otherwise.
    assert_eq!(strict.raw() + lax.raw(), 120);
}
