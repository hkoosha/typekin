use crate::fx_version::*;
use crate::*;

#[cfg(test)]
mod construction {
    use super::*;

    #[test]
    fn every_raw_value_constructs() {
        let lowest = FormatVersion::make(0);
        let highest = FormatVersion::make(u16::MAX);
        assert_eq!(lowest.raw(), 0);
        assert_eq!(highest.raw(), u16::MAX);
    }

    #[test]
    fn try_make_accepts_an_unsupported_version() {
        let raw = 7;
        let this = FormatVersion::try_make(raw);
        assert!(this.is_ok(), "{raw}");
        assert_eq!(this.unwrap().raw(), raw);
    }

    #[test]
    fn current_is_the_written_version() {
        assert_eq!(FormatVersion::CURRENT.raw(), 2);
        assert_eq!(WireVersion::CURRENT.raw(), 5);
    }

    #[test]
    fn current_at_the_raw_maximum() {
        assert_eq!(Revision::CURRENT.raw(), usize::MAX);
        assert!(Revision::CURRENT.is_supported());
    }

    #[test]
    fn current_is_supported_in_a_constant() {
        assert!(CURRENT_IS_SUPPORTED);
    }

    #[test]
    fn supported_is_the_set_as_written() {
        assert_eq!(FormatVersion::SUPPORTED, "1..=2");
        assert_eq!(WireVersion::SUPPORTED, "1..=3 | {5}");
    }

    #[test]
    fn display_writes_the_raw_version() {
        let version = FormatVersion::make(7);
        assert_eq!(version.to_string(), "7");
    }

    #[test]
    fn from_str_parses_an_unsupported_version() {
        let text = "9";
        let this = text.parse::<ParsedVersion>();
        assert!(this.is_ok(), "{text}");
        assert!(!this.unwrap().is_supported(), "{text}");
    }
}

#[cfg(test)]
mod support {
    use super::*;

    #[test]
    fn below_the_supported_set_is_unsupported() {
        let version = FormatVersion::make(0);
        assert!(!version.is_supported(), "{version:?}");
    }

    #[test]
    fn supported_bounds_are_supported() {
        let first = FormatVersion::make(1);
        let last = FormatVersion::make(2);
        assert!(first.is_supported(), "{first:?}");
        assert!(last.is_supported(), "{last:?}");
    }

    #[test]
    fn above_the_supported_set_is_unsupported() {
        let version = FormatVersion::make(3);
        assert!(!version.is_supported(), "{version:?}");
    }

    #[test]
    fn a_hole_in_the_supported_set_is_unsupported() {
        let hole = WireVersion::make(4);
        let after = WireVersion::make(5);
        assert!(!hole.is_supported(), "{hole:?}");
        assert!(after.is_supported(), "{after:?}");
    }

    #[test]
    fn require_supported_returns_a_supported_version() {
        let version = FormatVersion::make(1);
        let this = version.require_supported();
        assert_eq!(this, Ok(version));
    }

    #[test]
    fn require_supported_carries_the_version_found() {
        let raw = 7;
        let error = FormatVersion::make(raw).require_supported().unwrap_err();
        assert_eq!(error, FormatVersionUnsupported(raw));
        assert_eq!(error.0, raw);
    }

    #[test]
    fn require_supported_in_a_constant() {
        assert_eq!(REQUIRED_FOUND, Some(9));
    }
}

#[cfg(test)]
mod ordering {
    use super::*;

    #[test]
    fn versions_compare() {
        let older = FormatVersion::make(1);
        let newer = FormatVersion::make(2);
        assert!(older < newer);
        assert!(newer > older);
        assert_eq!(older.max(newer), newer);
    }

    #[test]
    fn unsupported_versions_compare() {
        let current = FormatVersion::CURRENT;
        let future = FormatVersion::make(7);
        assert!(current < future);
        assert_eq!(future.cmp(&future), core::cmp::Ordering::Equal);
    }
}

#[cfg(test)]
mod messages {
    use super::*;

    #[test]
    fn message_names_the_supported_set() {
        let error = FormatVersion::make(7).require_supported().unwrap_err();
        assert_eq!(error.message(), "FormatVersion: version not in 1..=2");
    }

    #[test]
    fn display_appends_the_version_found() {
        let raw = 7;
        let error = FormatVersion::make(raw).require_supported().unwrap_err();
        assert_eq!(
            error.to_string(),
            "FormatVersion: version not in 1..=2: 7",
            "{raw}",
        );
    }

    #[test]
    fn error_names_the_generated_error() {
        let raw = 4;
        let error: WireRejected =
            WireVersion::make(raw).require_supported().unwrap_err();
        assert_eq!(error, WireRejected(raw));
    }

    #[test]
    fn error_beside_an_unhidden_version() {
        let raw = 4;
        let error = Unhidden::make(raw).require_supported().unwrap_err();
        assert_eq!(error, UnhiddenUnsupported(raw));
        assert_eq!(error.to_string(), "Unhidden: version not in ..=3: 4");
    }

    #[test]
    fn noun_replaces_the_type() {
        let raw = 4;
        let error = WireVersion::make(raw).require_supported().unwrap_err();
        assert_eq!(
            error.message(),
            "wire protocol: version not in 1..=3 | {5}",
        );
        assert_eq!(
            error.to_string(),
            "wire protocol: version not in 1..=3 | {5}: 4",
            "{raw}",
        );
    }

    #[test]
    fn error_is_a_core_error() {
        fn is_error<E: core::error::Error>(_: &E) {}
        let error = FormatVersion::make(7).require_supported().unwrap_err();
        is_error(&error);
    }

    #[test]
    fn error_is_as_large_as_the_raw_version() {
        assert_eq!(size_of::<FormatVersionUnsupported>(), size_of::<u16>());
        assert_eq!(
            size_of::<Result<FormatVersion, FormatVersionUnsupported>>(),
            size_of::<Result<u16, u16>>(),
        );
    }
}

#[cfg(test)]
mod serde_tokens {
    use serde_test::{
        Token,
        assert_de_tokens,
        assert_tokens,
    };

    use super::*;

    #[test]
    fn round_trip_writes_the_raw_version() {
        let version = FormatVersion::CURRENT;
        assert_tokens(&version, &[Token::U16(2)]);
    }

    #[test]
    fn unsupported_version_deserializes_and_is_then_rejected() {
        let found = FormatVersion::make(7);
        assert_de_tokens(&found, &[Token::U16(7)]);
        let error = found.require_supported().unwrap_err();
        assert_eq!(error.to_string(), "FormatVersion: version not in 1..=2: 7");
    }
}

#[cfg(test)]
mod absent {
    use super::*;

    #[test]
    fn no_arithmetic() {
        assert_not_impl!(FormatVersion: core::ops::Add<FormatVersion>);
        assert_not_impl!(FormatVersion: core::ops::Sub<FormatVersion>);
        assert_not_impl!(FormatVersion: core::ops::Add<u16>);
        assert_no_method!(FormatVersion, checked_add);
        assert_no_method!(FormatVersion, saturating_add);
    }

    #[test]
    fn no_steps() {
        assert_no_method!(FormatVersion, next);
        assert_no_method!(FormatVersion, saturating_next);
    }

    #[test]
    fn no_comparison_with_the_primitive() {
        assert_not_impl!(FormatVersion: PartialEq<u16>);
        assert_not_impl!(FormatVersion: PartialOrd<u16>);
    }

    #[test]
    fn no_map() {
        assert_no_method!(FormatVersion, map);
        assert_no_method!(FormatVersion, try_map);
    }

    #[test]
    fn error_has_no_hash() {
        assert_not_impl!(WireRejected: core::hash::Hash);
    }
}
