use typekin::rt::HexBytes;

/// Every array is valid: `Construct` and `Infallible`.
#[typekin::bytes(with = [rt, serde, from_str, display])]
pub(crate) struct Uid([u8; 4]);

/// Upper-case digits.
#[typekin::bytes(fmt = hex_upper, with = [rt, display])]
pub(crate) struct Mac([u8; 3]);

pub(crate) const fn not_all_zero(bytes: &[u8; 2]) -> bool {
    return bytes[0] != 0 || bytes[1] != 0;
}

/// Validated, with a named error.
#[typekin::bytes(
    valid = not_all_zero,
    error = SerialError,
    with = [rt, serde, from_str],
)]
pub(crate) struct Serial([u8; 2]);

/// The hex digits of any bytes type, through the runtime alone.
pub(crate) fn digits<const N: usize, T: HexBytes<N>>(
    bytes: &[u8; N]
) -> T::Text {
    return T::encode(bytes);
}
