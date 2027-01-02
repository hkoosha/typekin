//! Error messages, put together by hand because constants can't use `format!`.

use crate::v1::IntValue;

/// An error message. A proof panics with it, and the compiler shows it.
// FIXME: drop once `panic!` can format its arguments in constants.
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

    /// Adds `text`. What doesn't fit is cut off.
    pub const fn push(
        &mut self,
        text: &str,
    ) {
        let (_, free) = self.bytes.split_at_mut(self.len);
        let (text, _) = text.split_at(text.floor_char_boundary(free.len()));
        let (used, _) = free.split_at_mut(text.len());
        used.copy_from_slice(text.as_bytes());
        self.len += text.len();
    }

    /// Adds `value` as a decimal number.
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

/// Stops the build with `head`, then the value that doesn't fit.
// FIXME: drop for `panic!("{head}{value}")` once it can format in constants.
pub(crate) const fn fail_with_value(
    head: &str,
    value: IntValue,
) -> ! {
    let mut message = Message::new();
    message.push(head);
    message.push_value(value);
    panic!("{}", message.as_str());
}

/// What `form` holds. If there is no form, this stops the build with `head`,
/// then the reason.
#[must_use]
pub(crate) const fn form_or_fail<T: Copy>(
    form: Result<T, &str>,
    head: &str,
) -> T {
    return match form {
        Ok(it) => it,
        Err(reason) => fail_with_reason(head, reason),
    };
}

/// Stops the build with `head`, then why the proof isn't possible.
// FIXME: drop for `panic!("{head}{reason}")` once it can format in constants.
pub(crate) const fn fail_with_reason(
    head: &str,
    reason: &str,
) -> ! {
    let mut message = Message::new();
    message.push(head);
    message.push(reason);
    panic!("{}", message.as_str());
}
