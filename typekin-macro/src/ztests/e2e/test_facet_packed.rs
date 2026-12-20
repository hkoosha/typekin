use typekin::facet::Typekin;
use typekin::prelude::*;

use crate::fx_facet_packed::*;
use crate::*;

#[cfg(test)]
mod base {
    use super::*;

    #[test]
    fn try_construct_validates_as_try_make_does() {
        let (valid, gap, field) = (0b1000_0011, 0b0000_1001, 0b0000_0111);
        assert_eq!(Frame::try_construct(valid).unwrap().raw(), valid);
        assert_eq!(Frame::try_construct(gap).unwrap_err(), gap);
        assert_eq!(Frame::try_construct(field).unwrap_err(), field);
    }

    #[test]
    fn raw_round_trips_through_try_construct() {
        let frame = Frame::try_make(0b1000_0010).unwrap();
        assert_eq!(rebuilt(frame).unwrap().gauge().raw(), 2);
    }

    #[test]
    fn try_construct_rejects_with_the_named_error() {
        let raw = 0;
        assert_eq!(
            Packet::try_construct(raw).unwrap_err(),
            PacketError::Invalid(raw)
        );
    }

    #[test]
    fn value_message_is_the_record_s() {
        assert_eq!(
            Frame::FAILURE_VALUE,
            "Frame: value has unclaimed bits set or an invalid field"
        );
    }

    #[test]
    fn a_record_has_no_construct() {
        assert_not_impl!(Frame: typekin::facet::Construct);
    }

    #[test]
    fn fields_stay_generated() {
        let frame = Frame::make(FrameValues {
            gauge: Gauge::try_make(4).unwrap(),
            flag: true,
        });
        assert!(frame.flag(), "{frame:?}");
        assert_eq!(frame.with_flag(false).raw(), 4);
    }
}
