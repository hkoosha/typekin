use core::time::Duration;

#[typekin::duration(
    unit = millis,
    domain = 1..=300_000,
    with = [serde, from_str, display, math_add],
    friend = _(Duration) -> [Make, Rel],
)]
pub struct Timeout(Duration);

#[typekin::duration(unit = secs, domain = 1..=86_400)]
pub struct Expiry(Duration);

fn main() {
    let timeout = Timeout::try_from_count(500).unwrap();
    let duration: Duration = timeout.into();
    assert_eq!(duration, timeout.get());
    assert_eq!(timeout.count(), 500);
    println!("timeout: {timeout} ms, {timeout:?}");

    let fraction = Duration::from_micros(1500);
    assert_eq!(Timeout::try_make(fraction), Err(fraction));
    println!("1.5ms rejected: true");

    const QUICK: Timeout = timeout!(250);
    assert_eq!(QUICK + QUICK, timeout);
    assert_eq!(QUICK.checked_add(timeout!(300_000)), None);
    assert!(timeout > Duration::from_millis(499));
    assert_eq!(Timeout::of(Duration::from_secs(1)).count(), 1000);

    assert_eq!("500".parse::<Timeout>(), Ok(timeout));
    assert!("500ms".parse::<Timeout>().is_err());

    let expiry = Expiry::try_make(Duration::from_secs(3600)).unwrap();
    println!("expiry: {} s", expiry.count());
    println!(
        "too long rejected: {}",
        Expiry::try_from_count(86_401).is_err()
    );

    assert_eq!(Timeout::MIN.get(), Duration::from_millis(1));
    assert_eq!(Timeout::MAX.count(), 300_000);
    assert_eq!(Timeout::DOMAIN, "1..=300_000");
    let clamped = Timeout::from_count_clamped(400_000);
    assert_eq!(clamped, Timeout::MAX);
    println!("400000 clamped into {}: {clamped} ms", Timeout::DOMAIN);

    serde_test::assert_tokens(&timeout, &[serde_test::Token::U64(500)]);
    serde_test::assert_de_tokens_error::<Timeout>(
        &[serde_test::Token::U64(500_000)],
        "Timeout: millis not in 1..=300_000: 500000",
    );
    println!("serde reads and writes the count: true");
}
