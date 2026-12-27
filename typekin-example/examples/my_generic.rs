//! Generic parameters only tell types apart: they take no space, and every
//! method and operator works for each of them. `Offset<Sent>` and
//! `Offset<Received>` hold the same number, but can't be mixed up.

struct Sent;
struct Received;

/// How many bytes a chunk has.
#[typekin::integral(domain = 1..=1400, with = human_readable)]
struct ChunkLen(u16);

/// How many bytes went in one direction.
#[typekin::sequential(
    domain = ..=1_000_000,
    friend = Math + Within for ChunkLen,
    with = human_readable,
)]
struct Offset<Direction>(u32);

/// The other side has received everything up to here. Only an `Offset` of the
/// same direction is a friend.
#[typekin::integral(
    domain = ..=2_000_000,
    friend = Within for Offset<Direction>,
    with = human_readable,
)]
struct Confirmed<Direction>(u64);

fn main() {
    let sent = Offset::<Sent>::try_make(3000).unwrap();
    let received = Offset::<Received>::try_make(3000).unwrap();
    let len = ChunkLen::try_make(1400).unwrap();

    // Rejected by the types: `sent + received` and `sent == received`.
    assert_eq!(sent.raw(), received.raw());
    assert_eq!((sent + len).raw(), 4400);
    assert_eq!((sent + sent - len).raw(), 4600);
    // Every `ChunkLen` is a valid `Offset`, so this needs no check.
    assert_eq!(Offset::<Received>::of(len).raw(), 1400);
    // Rejected by the types: `Confirmed::<Sent>::of(received)`.
    assert_eq!(Confirmed::<Sent>::of(sent).raw(), 3000);
    assert_eq!(size_of::<Offset<Sent>>(), size_of::<u32>());
}
