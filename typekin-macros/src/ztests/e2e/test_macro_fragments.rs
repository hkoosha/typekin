//! Declarations whose types arrive as `macro_rules!` `$t:ty` fragments.

use core::time::Duration;

use crate::fx_macro_fragments::*;

#[cfg(test)]
mod fragments {
    use super::*;

    #[test]
    fn integral_field_from_a_fragment() {
        let (valid, invalid) = (5_u32, 0_u32);
        let this = Count::try_make(valid);
        assert!(this.is_ok(), "{valid}");

        assert_eq!(this.unwrap().raw(), valid);
        assert_eq!(Count::try_make(invalid), Err(invalid));
    }

    #[test]
    fn float_field_from_a_fragment() {
        let (valid, invalid) = (0.5_f64, 2.0_f64);
        let this = Ratio::try_make(valid);
        assert!(this.is_ok(), "{valid}");

        assert_eq!(this.unwrap().raw(), valid);
        assert_eq!(Ratio::try_make(invalid), Err(invalid));
    }

    #[test]
    fn string_text_from_a_fragment() {
        let (valid, invalid) = ("label", "");
        let this = Label::try_from_str(valid);
        assert!(this.is_ok(), "{valid}");

        assert_eq!(this.unwrap().as_str(), valid);
        assert!(Label::try_from_str(invalid).is_err(), "{invalid:?}");
    }

    #[test]
    fn static_str_text_from_a_fragment() {
        let (valid, invalid) = ("label", "");
        let this = StaticLabel::try_make(valid);
        assert!(this.is_ok(), "{valid}");

        assert_eq!(this.unwrap().raw(), valid);
        assert_eq!(StaticLabel::try_make(invalid), Err(()));
    }

    #[test]
    fn boxed_text_from_a_fragment() {
        let (valid, invalid) =
            (Box::<str>::from("label"), Box::<str>::from(""));
        let this = BoxedLabel::try_make(valid);
        assert!(this.is_ok(), "label");

        assert_eq!(&*this.unwrap().into_inner(), "label");
        assert_eq!(BoxedLabel::try_make(invalid), Err(()));
    }

    #[test]
    fn parsed_type_from_a_fragment() {
        let text = "443";
        let this = Digits::try_from_str(text);
        assert!(this.is_ok(), "{text}");

        let port: u16 = this.unwrap().parsed();
        assert_eq!(port, 443);
    }

    #[test]
    fn bytes_array_from_a_fragment() {
        let raw = [
            0x01,
            0x02,
            0xab,
            0xff,
        ];
        let tag = Tag4::from_bytes(raw);

        assert_eq!(tag.raw(), raw);
        assert_eq!(format!("{tag:?}"), "Tag4(0102abff)");
    }

    #[test]
    fn duration_field_from_a_fragment() {
        let count = 90;
        let this = Seconds::try_from_count(count);
        assert!(this.is_ok(), "{count}");

        assert_eq!(this.unwrap().raw(), Duration::from_secs(count));
    }

    #[test]
    fn packed_field_types_from_fragments() {
        let level = Level::try_make(3).unwrap();
        let record = Record::make(RecordValues {
            level,
            flag: true,
            byte: 0xab,
        });

        assert_eq!(record.level(), level);
        assert!(record.flag());
        assert_eq!(record.byte(), 0xab);
        assert_eq!(record.raw(), 0xab_0b);
    }

    #[test]
    fn friend_from_a_fragment() {
        let source = 7_u16;
        let this = Befriended::of(source);

        assert_eq!(this.raw(), u32::from(source));
    }

    #[test]
    fn error_from_a_fragment() {
        let invalid = 0_u32;
        let this = Errored::try_make(invalid);

        assert_eq!(this, Err(ErroredError::Invalid(invalid)));
    }

    #[test]
    fn bitflag_repr_from_a_fragment() {
        let both = ModeValue::from(Mode::Read) | Mode::Write;
        let raw: u8 = both.raw();

        assert_eq!(raw, 0b11);
    }
}
