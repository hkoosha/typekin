//! The text of a failed proof, built in constant evaluation, where `format!`
//! is not available.

use crate::IntValue;

/// A message built without `format!`, which constants cannot call. A proof
/// panics with it; the macro reports it as a compile error.
pub struct Message {
    bytes: [u8; 512],
    len: usize,
}

impl Default for Message {
    fn default() -> Self {
        return Self::new();
    }
}

impl Message {
    #[must_use]
    pub const fn new() -> Self {
        return Self {
            bytes: [0; 512],
            len: 0,
        };
    }

    /// Appends `text`, dropping the characters that do not fit.
    pub const fn push(
        &mut self,
        text: &str,
    ) {
        let bytes = text.as_bytes();
        let mut index = 0;
        while index < bytes.len() {
            let lead = bytes[index];
            let width = if lead < 0x80 {
                1
            }
            else if lead >= 0xf0 {
                4
            }
            else if lead >= 0xe0 {
                3
            }
            else {
                2
            };
            if self.len + width > self.bytes.len() {
                return;
            }
            let mut offset = 0;
            while offset < width {
                self.bytes[self.len] = bytes[index + offset];
                self.len += 1;
                offset += 1;
            }
            index += width;
        }
    }

    /// Appends `value` in decimal.
    pub const fn push_value(
        &mut self,
        value: IntValue,
    ) {
        if value.negative {
            self.push("-");
        }
        let mut digits = [0u8; 39];
        let mut count = 0;
        let mut rest = value.magnitude;
        loop {
            digits[count] = b'0' + (rest % 10) as u8;
            count += 1;
            rest /= 10;
            if rest == 0 {
                break;
            }
        }
        while count > 0 && self.len < self.bytes.len() {
            count -= 1;
            self.bytes[self.len] = digits[count];
            self.len += 1;
        }
    }

    #[must_use]
    pub const fn as_str(&self) -> &str {
        let (text, _) = self.bytes.split_at(self.len);
        return match core::str::from_utf8(text) {
            Ok(it) => it,
            Err(_) => "",
        };
    }
}

/// Fails the proof with `head`, then the value that does not fit.
pub(crate) const fn fail_with_value(
    head: &str,
    value: IntValue,
) -> ! {
    let mut message = Message::new();
    message.push(head);
    message.push_value(value);
    panic!("{}", message.as_str());
}

/// Fails the proof with `head`, then why it could not run.
pub(crate) const fn fail_with_reason(
    head: &str,
    reason: &str,
) -> ! {
    let mut message = Message::new();
    message.push(head);
    message.push(reason);
    panic!("{}", message.as_str());
}
