//! `lit!` makes a value from a constant and checks it at compile time.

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

use typekin::lit;

#[typekin::integral(domain = 1..=1023 | 49_152..=65_535)]
pub struct Port(u16);

#[typekin::integral(
    tree = Direction {
        In,
        Out,
    },
    domain = 1..,
)]
pub struct Packet<D: Direction>(u32);

// `lit!(0 as Port)` would not compile:
// error[E0080]: evaluation panicked: Port: value not in 1..=1023 | 49_152..=65_535
const HTTPS: Port = lit!(443 as Port);

fn first<D: Direction>() -> Packet<D> {
    // Inside generic code, the `const` form takes the parameters around it.
    return lit!(const 1 as Packet<D>);
}

fn main() {
    let ssh = lit!(22 as Port);
    let inbound: Packet<In> = first();
    let outbound = lit!(7 as Packet<Out>);

    println!("{} {}", HTTPS.raw(), ssh.raw());
    println!("{} {}", inbound.raw(), outbound.raw());
}
