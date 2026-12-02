use typekin::rt::prelude::*;

use crate::fx_rt_text::*;
use crate::*;

#[cfg(test)]
mod reads {
    use super::*;

    #[test]
    fn reads_the_string() {
        let note = Note::try_from_str("héllo").unwrap();
        assert_eq!(note.as_str(), "héllo");
        assert_eq!(note.len(), 6);
        assert_eq!(length(&note), 6);
        assert!(!note.is_empty(), "{note:?}");
        assert_eq!(note.as_bytes(), "héllo".as_bytes());
        assert!(note.capacity() >= 6, "{note:?}");
    }

    #[test]
    fn into_bytes_gives_up_the_string() {
        let note = Note::try_from_str("abc").unwrap();
        assert_eq!(note.into_bytes(), b"abc".to_vec());
    }

    #[test]
    fn as_string_lends_the_field() {
        let note = Note::try_from_str("abc").unwrap();
        assert_eq!(note.as_string(), "abc");
    }

    #[test]
    fn alloc_text_reads_the_same() {
        let note = CoreNote::try_from_str("abc").unwrap();
        assert_eq!(note.len(), 3);
    }
}

#[cfg(test)]
mod edits {
    use super::*;

    #[test]
    fn valid_edit_builds() {
        let tag = Tag::try_from_str("ab").unwrap();
        let this = tag.try_push('c');
        assert!(this.is_ok(), "push");
        assert_eq!(this.unwrap().as_str(), "abc");
    }

    #[test]
    fn invalid_edit_is_rejected() {
        let tag = Tag::try_from_str("abcdefgh").unwrap();
        let this = tag.try_push('i');
        assert!(this.is_err(), "push past the length");
    }

    #[test]
    fn edit_rejects_with_the_named_error() {
        let color = Color::try_from_str("red").unwrap();
        let this = appended(color, "dish");
        assert_eq!(this.unwrap_err(), ColorError);
    }

    #[test]
    fn edits_through_generic_code() {
        let note = Note::try_from_str("ab").unwrap();
        assert_eq!(appended(note, "cd").unwrap().as_str(), "abcd");
    }

    #[test]
    fn remove_returns_the_character() {
        let tag = Tag::try_from_str("abc").unwrap();
        let (tag, removed) = tag.try_remove(1).unwrap();
        assert_eq!((tag.as_str(), removed), ("ac", 'b'));
    }

    #[test]
    fn pop_returns_the_last_character() {
        let tag = Tag::try_from_str("ab").unwrap();
        let (tag, popped) = tag.try_pop().unwrap();
        assert_eq!((tag.as_str(), popped), ("a", Some('b')));
    }

    #[test]
    fn clear_is_validated() {
        let tag = Tag::try_from_str("ab").unwrap();
        assert!(tag.try_clear().is_err(), "empty tag");
    }

    #[test]
    fn range_and_retain_edits() {
        let note = Note::try_from_str("hello").unwrap();
        let note = note.try_replace_range(1..3, "EL").unwrap();
        assert_eq!(note.as_str(), "hELlo");
        let note = note.try_retain(char::is_lowercase).unwrap();
        assert_eq!(note.as_str(), "hlo");
    }
}

#[cfg(test)]
mod strict {
    use super::*;

    #[test]
    fn strict_is_the_enforcement() {
        assert!(<StrictNote as TextEdit>::STRICT, "strict");
        assert!(!<Note as TextEdit>::STRICT, "invariant");
    }

    #[test]
    #[should_panic(
        expected = "StrictNote: index outside the text or inside a character"
    )]
    fn strict_edit_panics_with_the_index_message() {
        let note = StrictNote::try_from_str("aé").unwrap();
        let _ = note.try_insert(2, 'x');
    }

    #[test]
    #[should_panic(expected = "is not a char boundary")]
    fn invariant_remove_leaves_the_index_to_string() {
        let note = Note::try_from_str("aé").unwrap();
        let inside = 2;
        let _ = note.try_remove(inside);
    }

    #[test]
    fn index_message_is_published() {
        let this = messages::<StrictNote>();
        assert_eq!(
            this.text_index,
            "StrictNote: index outside the text or inside a character"
        );
    }
}

#[cfg(test)]
mod base {
    use super::*;

    #[test]
    fn try_construct_validates_as_try_make_does() {
        let (short, long) = (String::from("ab"), String::from("abcdefghi"));
        assert!(Tag::try_construct(short).is_ok(), "short");
        assert!(Tag::try_construct(long).is_err(), "long");
    }

    #[test]
    fn raw_gives_up_the_string() {
        let tag = Tag::try_from_str("ab").unwrap();
        assert_eq!(Typekin::raw(tag), "ab");
    }
}

/// Without the runtime's traits in scope: what remains inherent.
#[cfg(test)]
mod inherent {
    use crate::fx_rt_text::*;
    use crate::*;

    #[test]
    fn string_methods_are_no_inherent_methods_under_rt() {
        assert_no_method!(Note, try_push);
        assert_no_method!(Note, len);
        assert_no_method!(Note, into_bytes);
    }
}
