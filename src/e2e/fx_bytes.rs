use core::fmt::{
    Display,
    Write as _,
};

pub(crate) const UID_BYTES: [u8; 12] = [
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

pub(crate) const UID_TEXT: &str = "00a102030405060708090aff";

#[typekin::bytes(
    len = 12,
    fmt = hex_lower,
    error = DeviceUidError,
    with = [serde, from_str, display],
)]
pub(crate) struct DeviceUid([u8; 12]);

pub(crate) const UID: DeviceUid = DeviceUid::from_bytes(UID_BYTES);

pub(crate) const UID_RAW: [u8; 12] = UID.to_bytes();

#[typekin::bytes(fmt = hex_upper, with = [serde, display])]
pub(crate) struct UpperMac([u8; 6]);

pub(crate) const fn not_all_zero(bytes: &[u8; 4]) -> bool {
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != 0 {
            return true;
        }
        index += 1;
    }
    return false;
}

pub(crate) const fn not_all_ones(bytes: &[u8; 4]) -> bool {
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != 0xff {
            return true;
        }
        index += 1;
    }
    return false;
}

#[typekin::bytes(
    valid = [not_all_zero, not_all_ones],
    error = SerialError,
    with = [serde, from_str, display],
)]
pub(crate) struct Serial([u8; 4]);

#[typekin::bytes(valid = not_all_zero, with = [serde, from_str])]
pub(crate) struct PlainSerial([u8; 4]);

pub(crate) const fn tag_not_zero(bytes: &[u8; 2]) -> bool {
    return bytes[0] != 0 || bytes[1] != 0;
}

#[typekin::bytes(valid = tag_not_zero, error = TagError, with = from_str)]
pub(crate) struct Tag([u8; 2]);

#[typekin::bytes(
    noun = "device id",
    valid = not_all_zero,
    error = DeviceIdError,
    with = [serde, from_str],
)]
pub(crate) struct DeviceId([u8; 4]);

#[typekin::bytes(
    message = "the serial number is blank",
    valid = not_all_zero,
    error = BlankSerialError,
    with = from_str,
)]
pub(crate) struct BlankSerial([u8; 4]);

#[typekin::bytes]
pub(crate) struct Bare([u8; 3]);

#[typekin::bytes(without = [debug, hash, ord])]
pub(crate) struct Minimal([u8; 3]);

#[typekin::bytes(konst = nightly)]
pub(crate) struct ConstEq([u8; 2]);

pub(crate) fn not_zero_at_runtime(bytes: &[u8; 2]) -> bool {
    return bytes
        != &[
            0,
            0,
        ];
}

#[typekin::bytes(konst = none, valid = not_zero_at_runtime)]
pub(crate) struct RuntimeChecked([u8; 2]);

#[typekin::bytes]
#[derive(Default)]
pub(crate) struct Wide([u8; 40]);

#[typekin::bytes(hide_in = none, with = display)]
pub(crate) struct Open([u8; 2]);

/// The field, reachable from the defining module without `hide_in`.
pub(crate) fn open_field(value: &Open) -> [u8; 2] {
    return value.0;
}

/// Text written into a fixed buffer, so writing it allocates nothing.
pub(crate) struct StackText {
    bytes: [u8; 128],
    len: usize,
}

impl StackText {
    pub(crate) fn as_str(&self) -> &str {
        return core::str::from_utf8(&self.bytes[..self.len]).unwrap();
    }
}

impl core::fmt::Write for StackText {
    fn write_str(
        &mut self,
        text: &str,
    ) -> core::fmt::Result {
        let end = self.len + text.len();
        let Some(target) = self.bytes.get_mut(self.len..end)
        else {
            return Err(core::fmt::Error);
        };
        target.copy_from_slice(text.as_bytes());
        self.len = end;
        return Ok(());
    }
}

/// `value`'s `Display` in a `StackText`.
pub(crate) fn render(value: impl Display) -> StackText {
    let mut text = StackText {
        bytes: [0; 128],
        len: 0,
    };
    write!(text, "{value}").unwrap();
    return text;
}
