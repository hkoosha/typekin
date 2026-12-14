//! Counters only step by one: `FIRST`, `next`, `saturating_next`, and
//! `checked_next`, with linear ordering and no arithmetic operators.

#[typekin::counter(domain = 1.., with = human_readable)]
struct ControlRevision(u64);

#[typekin::integral(
    profile = [counter, checked],
    domain = ..=3,
    with = human_readable,
)]
struct Retry(u8);

fn main() {
    let first = ControlRevision::FIRST;
    let second = first.next();

    // Rejected by the types: `first + 1u64`, `second - first`, `-first`.
    assert!(first < second);
    assert_eq!(second.raw(), 2);
    assert_eq!(size_of::<Option<ControlRevision>>(), size_of::<u64>());
    let newest = ControlRevision::try_make(u64::MAX).unwrap();
    assert_eq!(newest.checked_next(), None);

    let last = Retry::try_make(3).unwrap();
    assert_eq!(Retry::FIRST.next().map(Retry::raw), Ok(1));
    assert_eq!(last.next(), Err(Some(4)));
    assert_eq!(last.saturating_next(), last);
    assert_eq!(last.checked_next(), None);
}
