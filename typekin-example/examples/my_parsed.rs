use std::net::SocketAddr;

fn nonzero_port(value: &str) -> bool {
    return !value.ends_with(":0");
}

// `SocketAddr`'s `FromStr` is not `const`, so no function here can be either.
#[typekin::text(
    without = konst,
    parsed = std::net::SocketAddr,
    domain = self::nonzero_port(_),
    error = BindAddressError,
)]
pub struct BindAddress(String);

fn main() {
    let bind = BindAddress::try_from_str("127.0.0.1:8080").unwrap();
    let address: SocketAddr = bind.parsed();
    println!("parsed: {address}");

    let garbled = BindAddress::try_from_str("localhost").unwrap_err();
    println!("{garbled}");

    let unbound = BindAddress::try_from_str("127.0.0.1:0").unwrap_err();
    println!("{unbound}");
}
