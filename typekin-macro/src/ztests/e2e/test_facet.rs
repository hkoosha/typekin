use typekin::facet::Typekin;
use typekin::prelude::*;

use crate::fx_facet::*;
use crate::*;

#[cfg(test)]
mod base {
    use super::*;

    #[test]
    fn try_construct_accepts_a_valid_value() {
        let raw = 443;
        let this = rebuild::<Port>(raw);
        assert!(this.is_ok(), "{raw}");
        assert_eq!(this.unwrap().raw(), raw);
    }

    #[test]
    fn try_construct_rejects_as_try_make_does() {
        let raw = 0;
        let this = rebuild::<Port>(raw);
        assert!(this.is_err(), "{raw}");
        assert_eq!(this.unwrap_err(), Port::try_make(raw).unwrap_err());
    }

    #[test]
    fn try_construct_rejects_with_the_named_error() {
        let raw = 11;
        let this = rebuild::<Retry>(raw);
        assert!(this.is_err(), "{raw}");
        assert_eq!(this.unwrap_err(), RetryError::Invalid(raw));
    }

    #[test]
    fn raw_reads_the_value() {
        let raw = 993;
        let port = Port::try_make(raw).unwrap();
        assert_eq!(raw_of(port), raw);
    }

    #[test]
    fn raw_decodes_enum_storage() {
        let raw = 42;
        let percent = Percent::try_make(raw).unwrap();
        assert_eq!(raw_of(percent), raw);
    }

    #[test]
    fn float_backed_type_validates() {
        let inside = 0.5;
        let outside = 1.5;
        assert_eq!(rebuild::<Ratio>(inside).map(raw_of), Ok(inside));
        assert_eq!(rebuild::<Ratio>(outside).map(raw_of), Err(outside));
    }

    #[test]
    fn fixed_overlay_type_is_a_facet_type() {
        let raw = 7;
        assert_eq!(rebuild::<EchoId>(raw).map(raw_of), Ok(raw));
    }

    #[test]
    fn generic_type_is_a_facet_type() {
        let raw = 7;
        assert_eq!(rebuild::<Tagged<String>>(raw).map(raw_of), Ok(raw));
    }

    #[test]
    fn type_without_facet_has_no_facet_traits() {
        assert_not_impl!(WithoutFacet: Typekin);
    }
}

#[cfg(test)]
mod layout {
    #[test]
    fn generic_layout_uses_the_narrow_storage_primitive() {
        #[typekin::integral(domain = ..=100, overlay = narrow_storage, with = external)]
        struct Percent<T>(u64);

        const VALUE: Percent<String> = match Percent::try_make(100) {
            Ok(value) => value,
            Err(_) => panic!("valid percentage rejected"),
        };
        assert_eq!(size_of::<Percent<String>>(), size_of::<u8>());
        assert_eq!(VALUE.raw(), 100_u64);
    }

    #[test]
    #[should_panic(expected = "invalid integral storage size")]
    fn different_sizes_are_rejected() {
        typekin::facet::assert_layout::<[u8; 2], u8>();
    }

    #[test]
    #[should_panic(expected = "invalid integral storage alignment")]
    fn equal_sizes_do_not_mask_different_alignments() {
        #[repr(align(2))]
        struct Aligned;

        typekin::facet::assert_layout::<Aligned, ()>();
    }
}

#[cfg(test)]
mod messages {
    use super::*;

    #[test]
    fn messages_hold_the_type_literals() {
        assert_eq!(failure_value::<Port>(), "Port: value not in 1..=1023");
        assert_eq!(
            failure_result::<Port>(),
            "Port: operation result not in 1..=1023"
        );
        assert_eq!(failure_map::<Port>(), "Port: map result not in 1..=1023");
        assert_eq!(failure_overflow::<Port>(), "Port: arithmetic overflow");
    }

    #[test]
    fn messages_follow_the_noun() {
        assert_eq!(failure_value::<RetryLimit>(), "retry limit not in 1..=10");
        assert_eq!(
            failure_result::<RetryLimit>(),
            "retry limit: operation result not in 1..=10"
        );
    }

    #[test]
    fn messages_are_constants() {
        const VALUE: &str = Port::FAILURE_VALUE;
        assert_eq!(VALUE, "Port: value not in 1..=1023");
    }
}

#[cfg(test)]
mod construct {
    use super::*;

    #[test]
    fn construct_builds_an_unvalidated_value() {
        let raw = 7;
        let plain: Plain = construct(raw);
        assert_eq!(plain.raw(), raw);
    }

    #[test]
    fn validated_type_does_not_construct() {
        assert_not_impl!(Port: Construct);
    }
}

#[cfg(test)]
mod friend {
    use super::*;

    #[test]
    fn a_positive_percentage_converts_to_a_count() {
        let raw = 1;
        let percent = Percent::try_make(raw).unwrap();
        let count = Count::try_of(percent);

        assert_eq!(count.map(raw_of), Ok(u32::from(raw)));
    }

    #[test]
    fn a_percentage_of_zero_is_rejected_before_non_zero_storage() {
        let raw = 0;
        let percent = Percent::try_make(raw).unwrap();
        let count = Count::try_of(percent);

        assert_eq!(count.unwrap_err(), Some(u32::from(raw)));
    }
}
