/// A device's 96-bit unique identifier, never all zero.
const fn not_zero(bytes: &[u8; 12]) -> bool {
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != 0 {
            return true;
        }
        index += 1;
    }
    return false;
}

#[typekin::bytes(
    len = 12,
    fmt = hex_lower,
    valid = not_zero,
    error = DeviceUidError,
    with = [serde, from_str, display],
)]
pub struct DeviceUid([u8; 12]);

/// A MAC-like address, written in upper case.
#[typekin::bytes(fmt = hex_upper, with = [display, from_str])]
pub struct Mac([u8; 6]);

const GATEWAY: Mac = Mac::from_bytes([
    0x00,
    0x1b,
    0x44,
    0x11,
    0x3a,
    0xb7,
]);

fn main() {
    let raw = [
        0x00,
        0xa1,
        0x02,
        0x03,
        0x04,
        0x05,
        0x06,
        0x07,
        0x08,
        0x09,
        0x0a,
        0xff,
    ];
    let uid = DeviceUid::try_from_bytes(raw).unwrap();
    assert_eq!(uid.to_string().len(), 24);
    println!("{uid} {uid:?}");

    let back: DeviceUid = "00A102030405060708090AFF".parse().unwrap();
    assert_eq!(back, uid);
    assert_eq!(back.bytes(), &raw);

    let short = "00a1".parse::<DeviceUid>().unwrap_err();
    println!("{short}");
    let digit = "00a102030405060708090afg".parse::<DeviceUid>().unwrap_err();
    println!("{digit}");
    let zero = DeviceUid::try_from_bytes([0; 12]).unwrap_err();
    println!("{zero}");

    println!("{GATEWAY} {:>14}|", Mac::from_bytes([0xff; 6]));
    let octets: [u8; 6] = GATEWAY.into();
    assert_eq!(octets[5], 0xb7);
}
