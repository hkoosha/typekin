use typekin::facet::{
    Text,
    TextEdit,
    Typekin,
};

/// Every `String` is valid.
#[typekin::text]
pub(crate) struct Note(String);

/// Declarative constraints: the edits validate through `try_construct`.
#[typekin::text(len = 1..=8)]
pub(crate) struct Tag(String);

/// A literal domain with a named error.
#[typekin::text(domain = {"red", "green"}, error = ColorError)]
pub(crate) struct Color(String);

/// `std = false`: the same facet traits over `alloc`'s `String`.
#[typekin::text(std = false)]
pub(crate) struct CoreNote(String);

/// The length of any text, through the facet crate alone.
pub(crate) fn length<T: Text>(it: &T) -> usize {
    return it.len();
}

/// `text` appended to any text, through the facet crate alone.
pub(crate) fn appended<T: TextEdit>(
    it: T,
    text: &str,
) -> Result<T, T::Error> {
    return it.try_push_str(text);
}
