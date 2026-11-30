use typekin::rt::{
    Text,
    TextEdit,
    Typekin,
};

/// Every `String` is valid.
#[typekin::text(with = rt)]
pub(crate) struct Note(String);

/// Declarative constraints: the edits validate through `try_construct`.
#[typekin::text(len = 1..=8, with = rt)]
pub(crate) struct Tag(String);

/// A literal domain with a named error.
#[typekin::text(domain = {"red", "green"}, error = ColorError, with = rt)]
pub(crate) struct Color(String);

/// `strict`: the edits test an index first (`TextEdit::STRICT`).
#[typekin::text(enforcement = strict, with = rt)]
pub(crate) struct StrictNote(String);

/// `std = false`: the same runtime traits over `alloc`'s `String`.
#[typekin::text(std = false, with = rt)]
pub(crate) struct CoreNote(String);

/// The length of any text, through the runtime alone.
pub(crate) fn length<T: Text>(it: &T) -> usize {
    return it.len();
}

/// `text` appended to any text, through the runtime alone.
pub(crate) fn appended<T: TextEdit>(
    it: T,
    text: &str,
) -> Result<T, T::Error> {
    return it.try_push_str(text);
}

pub(crate) fn messages<T: Typekin>() -> typekin::rt::Messages {
    return T::MESSAGES;
}
