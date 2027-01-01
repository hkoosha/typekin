use core::marker::Destruct;

/// `check` holds for every byte of `text`. An iterator's `all` is not
/// `const`, and the function in a `domain` of a const text is.
pub const fn every_byte(
    text: &str,
    check: impl [const] Fn(u8) -> bool + [const] Destruct,
) -> bool {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if !check(bytes[index]) {
            return false;
        }
        index += 1;
    }
    return true;
}
