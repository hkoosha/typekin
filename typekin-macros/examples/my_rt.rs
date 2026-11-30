//! `with = rt`: the type implements the runtime traits of `typekin::rt`
//! (`typekin`'s `rt` feature; `rt_std` and `rt_alloc` for float math and
//! text), so generic code can build and read any typekin wrapper. `make`,
//! `try_make`, and `raw` stay inherent `const fn`s; what the runtime
//! provides, such as `map`, the `core_int` functions, `try_into_*`, a
//! counter's `next`, a text's edits, a duration's checked operations, the
//! hex codec, and a bitflag's set algebra, is a trait method, in scope
//! through the prelude.

use core::time::Duration;

use typekin::rt::prelude::*;
use typekin::rt::{
    Limit,
    Nominal,
};

#[typekin::nominal(domain = 1..=1023, with = rt)]
struct Port(u16);

#[typekin::integral(with = rt)]
struct Count(u32);

#[typekin::limit(domain = 1..=10, with = rt)]
struct Retries(u8);

#[typekin::counter(domain = 1..=3, with = rt)]
struct Ticket(u8);

#[typekin::float(domain = 0.0..=1.0, math = std, with = rt)]
struct Share(f64);

#[typekin::text(len = 1..=8, with = rt)]
struct Tag(String);

#[typekin::duration(unit = secs, domain = 1..=60, with = rt)]
struct Window(Duration);

#[typekin::bytes(with = [rt, display])]
struct Uid([u8; 4]);

#[typekin::bitflag(with = [rt, display])]
#[repr(u8)]
enum Perm {
    Read = 0b001,
    Write = 0b010,
    Exec = 0b100,
}

#[typekin::packed(repr = u8, with = rt)]
struct Frame {
    #[bit(0)]
    pub(crate) on: bool,
}

/// Any wrapper from its raw value, through the runtime alone.
fn parse<T: Nominal<Raw = u16>>(text: &str) -> Option<T> {
    let raw = text.parse().ok()?;
    return T::try_construct(raw).ok();
}

/// One more, where the type allows it.
fn retry_once_more<T: Limit<Raw = u8>>(it: T) -> Option<T> {
    return it.try_map(|raw| raw + 1).ok();
}

/// The flags of any bitflag value, by name.
fn names<V: FlagSetNonConst>(value: V) -> Vec<&'static str> {
    return value.iter_names().map(|(name, _)| name).collect();
}

fn main() {
    let http: Port = parse("80").unwrap();
    let rejected = parse::<Port>("0");
    // `Construct` exists only where every raw value is valid.
    let count = Count::construct(3);
    let retries: Retries = "9".parse().unwrap();
    let ticket = Ticket::FIRST;

    assert_eq!(http.raw(), 80);
    assert!(rejected.is_none());
    assert_eq!(Port::MESSAGES.value, "Port: value not in 1..=1023");
    assert_eq!(retry_once_more(retries).map(Retries::raw), Some(10));
    assert!(retry_once_more(retries.map(|raw| raw + 1)).is_none());
    assert_eq!(count.count_ones(), 2);
    assert_eq!(count.try_into_u8(), Ok(3));
    assert_eq!(ticket.next().raw(), 2);
    assert_eq!(ticket.next().next().checked_next(), None);

    let share = Share::try_make(0.25).unwrap();
    assert_eq!(share.sqrt().raw(), 0.5);

    let tag = Tag::try_from_str("rt").unwrap().try_push('!').unwrap();
    assert_eq!((tag.as_str(), tag.len()), ("rt!", 3));
    assert!(tag.try_push_str(" too long").is_err());

    let window = Window::try_from_count(40).unwrap();
    assert_eq!(window.checked_add(window), None);
    assert_eq!(window.checked_div(2).map(Window::count), Some(20));

    let uid = Uid::construct([
        0xde,
        0xad,
        0xbe,
        0xef,
    ]);
    assert_eq!(uid.to_string(), "deadbeef");
    assert_eq!(Uid::decode("DEADBEEF"), Ok(uid.to_bytes()));

    let perms = Perm::Read | Perm::Exec;
    assert_eq!(perms.to_string(), "Read | Exec");
    assert_eq!(names(perms.complemented()), ["Write"]);

    let frame = Frame::try_construct(1).unwrap();
    assert!(frame.on());
    assert!(Frame::try_construct(2).is_err());

    println!("port {}, count {}", http.raw(), count.raw());
}
