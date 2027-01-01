use typekin::prelude::*;

use crate::fx_error::*;
use crate::fx_friendship::{
    CheckedNarrow,
    NamedNarrow,
};
use crate::*;

#[cfg(test)]
mod variants {
    use super::*;

    #[test]
    fn try_make_reports_an_invalid_value() {
        let raw = 70000;
        let made = Delay::try_make(raw);
        assert_eq!(made.err(), Some(DelayError::Invalid(raw)), "{raw}");
    }

    #[test]
    fn try_map_reports_the_invalid_mapped_value() {
        let delay = Delay::try_make(500).unwrap();
        let mapped = delay.try_map(|raw| raw + 100_000);
        assert_eq!(mapped.err(), Some(DelayError::Invalid(100_500)));
    }

    #[test]
    fn try_of_reports_an_invalid_friend_value() {
        let friend = 2000u16;
        let made = Gauge::try_of(friend);
        assert_eq!(made.err(), Some(GaugeError::Invalid(2000)), "{friend}");
    }

    #[test]
    fn operator_reports_an_invalid_result() {
        let lhs = Gauge::try_make(1000).unwrap();
        let rhs = Gauge::try_make(1).unwrap();
        let sum = lhs + rhs;
        assert_eq!(sum.err(), Some(GaugeError::Invalid(1001)));
    }

    #[test]
    fn operator_reports_a_missing_result_as_arithmetic() {
        let lhs = Gauge::try_make(5).unwrap();
        let zero = Gauge::try_make(0).unwrap();
        let quotient = lhs / zero;
        assert_eq!(quotient.err(), Some(GaugeError::Arithmetic));
    }

    #[test]
    fn unvalidated_operator_reports_overflow_as_arithmetic() {
        let lhs = Count::make(u32::MAX);
        let rhs = Count::make(1);
        let sum = lhs + rhs;
        assert_eq!(sum.err(), Some(CountError::Arithmetic));
    }

    #[test]
    fn sum_reports_an_invalid_result() {
        let values = [
            Portion::try_make(0.75).unwrap(),
            Portion::try_make(0.75).unwrap(),
        ];
        let sum = values.into_iter().sum::<Result<Portion, PortionError>>();
        assert_eq!(sum.err(), Some(PortionError::Invalid(1.5)));
    }

    #[test]
    fn produced_operator_skips_the_source_validation() {
        let lhs = Large::try_make(600).unwrap();
        let rhs = Large::try_make(600).unwrap();
        let produced = lhs + rhs;
        assert_eq!(produced, Ok(true));
    }

    #[test]
    fn produced_operator_reports_a_missing_result() {
        let lhs = Large::try_make(0).unwrap();
        let rhs = Large::try_make(1).unwrap();
        let produced = lhs - rhs;
        assert_eq!(produced.err(), Some(LargeError::Arithmetic));
    }

    #[test]
    fn float_try_make_reports_an_invalid_value() {
        let raw = 1.5;
        let made = Ratio::try_make(raw);
        assert_eq!(made.err(), Some(RatioError::Invalid(raw)), "{raw}");
    }

    #[test]
    fn generic_try_make_reports_an_invalid_value() {
        let raw = 3;
        let made = Tagged::<()>::try_make(raw);
        assert_eq!(made.err(), Some(TaggedError::Invalid(raw)), "{raw}");
    }

    #[test]
    fn from_str_reports_an_invalid_value_with_the_parse_error() {
        let text = "70000";
        let parsed = text.parse::<Delay>();
        assert_eq!(parsed.err(), Some(DelayParseError), "{text}");
    }

    #[test]
    fn from_str_reports_text_that_is_no_number_with_the_parse_error() {
        let text = "soon";
        let parsed = text.parse::<Delay>();
        assert_eq!(parsed.err(), Some(DelayParseError), "{text}");
    }

    #[test]
    fn packed_try_make_reports_an_invalid_record() {
        let raw = 10;
        let made = Header::try_make(raw);
        assert_eq!(made.err(), Some(HeaderError::Invalid(raw)), "{raw}");
    }

    #[test]
    fn bitflag_value_try_make_reports_an_invalid_value() {
        let bits = 4;
        let made = PermValue::try_make(bits);
        assert_eq!(made.err(), Some(PermValueError::Invalid(bits)), "{bits}");
    }

    #[test]
    fn bitflag_value_from_str_reports_an_unknown_name() {
        let text = "Exec";
        let parsed = text.parse::<PermValue>();
        assert_eq!(parsed.err(), Some(PermValueParseError), "{text}");
    }

    #[test]
    fn bitflag_value_from_str_reports_an_invalid_value() {
        let text = "0x4";
        let parsed = text.parse::<PermValue>();
        assert_eq!(parsed.err(), Some(PermValueParseError), "{text}");
    }
}

#[cfg(test)]
mod text {
    use super::*;

    #[test]
    fn try_make_reports_the_error() {
        let value = "Not A Slug".to_string();
        let made = Slug::try_make(value);
        assert_eq!(made.err(), Some(SlugError));
    }

    #[test]
    fn try_from_str_reports_the_error() {
        let value = "Not A Slug";
        let made = Slug::try_from_str(value);
        assert_eq!(made.err(), Some(SlugError), "{value}");
    }

    #[test]
    fn map_reports_the_error() {
        let slug = Slug::try_from_str("kebab").unwrap();
        let mapped = slug.map(|value| value.push('!'));
        assert_eq!(mapped.err(), Some(SlugError));
    }

    #[test]
    fn edit_forward_reports_the_error() {
        let slug = Slug::try_from_str("kebab").unwrap();
        let pushed = slug.try_push('!');
        assert_eq!(pushed.err(), Some(SlugError));
    }

    #[test]
    fn try_pop_reports_the_error() {
        let slug = Slug::try_from_str("k").unwrap();
        let popped = slug.try_pop();
        assert_eq!(popped.err(), Some(SlugError));
    }

    #[test]
    fn try_remove_reports_the_error() {
        let slug = Slug::try_from_str("k").unwrap();
        let removed = slug.try_remove(0);
        assert_eq!(removed.err(), Some(SlugError));
    }
}

#[cfg(test)]
mod messages {
    use super::*;

    #[test]
    fn invalid_message_names_the_type_and_the_domain() {
        let error = DelayError::Invalid(70000);
        assert_eq!(error.message(), "Delay: value not in 200..=60000");
    }

    #[test]
    fn invalid_display_writes_the_rejected_value() {
        let error = DelayError::Invalid(70000);
        assert_eq!(error.to_string(), "Delay: value not in 200..=60000: 70000");
    }

    #[test]
    fn arithmetic_message_names_the_missing_result() {
        let error = GaugeError::Arithmetic;
        assert_eq!(
            error.message(),
            "Gauge: operation has no result (overflow or division by zero)",
        );
        assert_eq!(error.to_string(), error.message());
    }

    #[test]
    fn float_display_writes_the_rejected_value() {
        let error = RatioError::Invalid(1.5);
        assert_eq!(error.to_string(), "Ratio: value not in 0.0..=1.0: 1.5");
    }

    #[test]
    fn callback_display_names_the_callback() {
        let error = TaggedError::Invalid(3);
        assert_eq!(error.to_string(), "Tagged: value rejected by is_even: 3");
    }

    #[test]
    fn message_is_const() {
        const MESSAGE: &str = DelayError::Invalid(1).message();
        assert_eq!(MESSAGE, "Delay: value not in 200..=60000");
    }

    #[test]
    fn string_text_unit_message_is_const() {
        const MESSAGE: &str = SlugError.message();
        assert_eq!(MESSAGE, "Slug: value rejected by is_slug");
    }

    #[test]
    fn parse_error_names_the_raw_type_and_the_domain() {
        let error = DelayParseError;
        assert_eq!(
            error.message(),
            "Delay: text not a u32 or value not in 200..=60000",
        );
        assert_eq!(error.to_string(), error.message());
    }

    #[test]
    fn unvalidated_parse_error_names_only_the_raw_type() {
        let error = CountParseError;
        assert_eq!(error.message(), "Count: text not a u32");
    }

    #[test]
    fn text_error_names_the_callback() {
        let error = SlugError;
        assert_eq!(error.message(), "Slug: value rejected by is_slug");
        assert_eq!(error.to_string(), error.message());
    }

    #[test]
    fn text_error_names_the_literal_set() {
        let error = ProtoError;
        assert_eq!(error.to_string(), "Proto: value not in {\"tcp\", \"udp\"}");
    }

    #[test]
    fn bitflag_value_error_names_the_value_type() {
        let error = PermValueError::Invalid(4);
        assert_eq!(error.to_string(), "PermValue: value not in ..=3: 4");
    }

    #[test]
    fn bitflag_value_parse_error_names_the_flag_syntax() {
        let error = PermValueParseError;
        assert_eq!(
            error.message(),
            "PermValue: text not Perm names and hex bits or value not in ..=3",
        );
    }

    #[test]
    fn packed_error_names_the_record_validation() {
        let error = HeaderError::Invalid(10);
        assert_eq!(
            error.message(),
            "Header: value has unclaimed bits set or an invalid field",
        );
    }
}

#[cfg(test)]
mod dyn_error {
    use super::*;

    fn delay_of(raw: u32) -> Result<Delay, Box<dyn core::error::Error>> {
        return Ok(Delay::try_make(raw)?);
    }

    fn slug_of(text: &str) -> Result<Slug, Box<dyn core::error::Error>> {
        return Ok(Slug::try_from_str(text)?);
    }

    fn delay_parsed(text: &str) -> Result<Delay, Box<dyn core::error::Error>> {
        return Ok(text.parse::<Delay>()?);
    }

    #[test]
    fn enum_converts_with_the_question_mark() {
        let raw = 70000;
        let made = delay_of(raw);
        assert!(made.is_err(), "{raw}");
        let error = made.unwrap_err();
        assert_eq!(error.to_string(), "Delay: value not in 200..=60000: 70000");
    }

    #[test]
    fn text_error_converts_with_the_question_mark() {
        let text = "Not A Slug";
        let made = slug_of(text);
        assert!(made.is_err(), "{text}");
        let error = made.unwrap_err();
        assert_eq!(error.to_string(), "Slug: value rejected by is_slug");
    }

    #[test]
    fn parse_error_converts_with_the_question_mark() {
        let text = "soon";
        let parsed = delay_parsed(text);
        assert!(parsed.is_err(), "{text}");
        let error = parsed.unwrap_err();
        assert_eq!(
            error.to_string(),
            "Delay: text not a u32 or value not in 200..=60000",
        );
    }
}

#[cfg(test)]
mod configured_variants {
    use super::*;

    #[test]
    fn validation_alone_has_only_invalid() {
        let raw_of = |error: DelayError| -> u32 {
            return match error {
                DelayError::Invalid(raw) => raw,
            };
        };
        assert_eq!(raw_of(DelayError::Invalid(7)), 7);
    }

    #[test]
    fn checked_without_validation_has_only_arithmetic() {
        let is_arithmetic = |error: CountError| -> bool {
            return match error {
                CountError::Arithmetic => true,
            };
        };
        assert!(is_arithmetic(CountError::Arithmetic));
    }
}

#[cfg(test)]
mod sizes {
    use super::*;

    #[test]
    fn try_make_keeps_its_size() {
        assert_eq!(
            size_of::<Result<Digit, DigitError>>(),
            size_of::<Result<PlainDigit, u8>>(),
        );
        assert_eq!(
            size_of::<Result<Delay, DelayError>>(),
            size_of::<Result<PlainDelay, u32>>(),
        );
        assert_eq!(
            size_of::<Result<WideDigit, WideDigitError>>(),
            size_of::<Result<PlainWideDigit, u64>>(),
        );
        assert_eq!(
            size_of::<Result<HugeDigit, HugeDigitError>>(),
            size_of::<Result<PlainHugeDigit, u128>>(),
        );
        assert_eq!(
            size_of::<Result<Ratio, RatioError>>(),
            size_of::<Result<PlainRatio, f64>>(),
        );
    }

    #[test]
    fn try_make_on_non_zero_storage_keeps_its_size() {
        assert_eq!(
            size_of::<Result<Slot8, Slot8Error>>(),
            size_of::<Result<PlainSlot8, u8>>(),
        );
        assert_eq!(
            size_of::<Result<Slot32, Slot32Error>>(),
            size_of::<Result<PlainSlot32, u32>>(),
        );
        assert_eq!(
            size_of::<Result<Slot64, Slot64Error>>(),
            size_of::<Result<PlainSlot64, u64>>(),
        );
        assert_eq!(
            size_of::<Result<Slot128, Slot128Error>>(),
            size_of::<Result<PlainSlot128, u128>>(),
        );
    }

    #[test]
    fn try_of_a_friend_that_may_not_fit_keeps_its_size() {
        let plain = size_of::<Result<CheckedNarrow, u8>>();
        assert_eq!(size_of_output(|| CheckedNarrow::try_of(1i16)), plain);
        assert_eq!(size_of_output(|| NamedNarrow::try_of(1i16)), plain);
    }

    #[test]
    fn operator_at_nothing_keeps_its_size() {
        let gauge8 = Gauge8::try_make(1).unwrap();
        let plain8 = PlainGauge8::try_make(1).unwrap();
        assert_eq!(
            size_of_output(|| gauge8 + gauge8),
            size_of_output(|| plain8 + plain8),
        );
        let gauge = Gauge::try_make(1).unwrap();
        let plain = PlainGauge::try_make(1).unwrap();
        assert_eq!(
            size_of_output(|| gauge + gauge),
            size_of_output(|| plain + plain),
        );
        let gauge64 = Gauge64::try_make(1).unwrap();
        let plain64 = PlainGauge64::try_make(1).unwrap();
        assert_eq!(
            size_of_output(|| gauge64 + gauge64),
            size_of_output(|| plain64 + plain64),
        );
        let gauge128 = Gauge128::try_make(1).unwrap();
        let plain128 = PlainGauge128::try_make(1).unwrap();
        assert_eq!(
            size_of_output(|| gauge128 + gauge128),
            size_of_output(|| plain128 + plain128),
        );
    }

    #[test]
    fn operator_on_non_zero_storage_keeps_its_size() {
        let stretch = Stretch::try_make(1).unwrap();
        let plain = PlainStretch::try_make(1).unwrap();
        assert_eq!(
            size_of_output(|| stretch + stretch),
            size_of_output(|| plain + plain),
        );
    }

    #[test]
    fn produced_operator_keeps_its_size() {
        let large = Large::try_make(1).unwrap();
        let plain_large = PlainLarge::try_make(1).unwrap();
        assert_eq!(
            size_of_output(|| large + large),
            size_of_output(|| plain_large + plain_large),
        );
        let widened = Widened::try_make(1).unwrap();
        let plain_widened = PlainWidened::try_make(1).unwrap();
        assert_eq!(
            size_of_output(|| widened + widened),
            size_of_output(|| plain_widened + plain_widened),
        );
        let successor = Successor::try_make(1).unwrap();
        let plain_successor = PlainSuccessor::try_make(1).unwrap();
        assert_eq!(
            size_of_output(|| successor + successor),
            size_of_output(|| plain_successor + plain_successor),
        );
    }

    #[test]
    fn pair_and_option_forwards_keep_their_size() {
        let delay = Delay::try_make(300).unwrap();
        let plain = PlainDelay::try_make(300).unwrap();
        assert_eq!(
            size_of_output(|| delay.overflowing_add(delay)),
            size_of_output(|| plain.overflowing_add(plain)),
        );
        assert_eq!(
            size_of_output(|| delay.checked_add(delay)),
            size_of_output(|| plain.checked_add(plain)),
        );
    }

    #[test]
    fn from_str_on_non_zero_storage_keeps_its_size() {
        assert_eq!(
            size_of::<Result<Slot8, Slot8ParseError>>(),
            size_of::<Result<PlainSlot8, ()>>(),
        );
        assert_eq!(
            size_of::<Result<Slot32, Slot32ParseError>>(),
            size_of::<Result<PlainSlot32, ()>>(),
        );
        assert_eq!(
            size_of::<Result<Slot64, Slot64ParseError>>(),
            size_of::<Result<PlainSlot64, ()>>(),
        );
        assert_eq!(
            size_of::<Result<Slot128, Slot128ParseError>>(),
            size_of::<Result<PlainSlot128, ()>>(),
        );
    }

    #[test]
    fn text_results_keep_their_size() {
        assert_eq!(
            size_of::<Result<Slug, SlugError>>(),
            size_of::<Result<PlainSlug, ()>>(),
        );
        assert_eq!(
            size_of::<Result<(Slug, char), SlugError>>(),
            size_of::<Result<(PlainSlug, char), ()>>(),
        );
        assert_eq!(
            size_of::<Result<(Slug, Option<char>), SlugError>>(),
            size_of::<Result<(PlainSlug, Option<char>), ()>>(),
        );
    }
}

#[cfg(test)]
mod unchanged_without_error {
    use super::*;

    #[test]
    fn try_make_keeps_the_raw_value() {
        let made: Result<PlainDelay, u32> = PlainDelay::try_make(70000);
        assert_eq!(made.err(), Some(70000));
    }

    #[test]
    fn from_str_keeps_the_unit_error() {
        let parsed: Result<PlainDelay, ()> = "70000".parse();
        assert_eq!(parsed.err(), Some(()));
    }

    #[test]
    fn operator_keeps_the_optional_raw_value() {
        let gauge = PlainGauge::try_make(1000).unwrap();
        let sum: Result<PlainGauge, Option<u32>> = gauge + gauge;
        assert_eq!(sum.err(), Some(Some(2000)));
    }

    #[test]
    fn text_keeps_the_unit_error() {
        let made: Result<PlainSlug, ()> = PlainSlug::try_from_str("A");
        assert_eq!(made.err(), Some(()));
    }

    #[test]
    fn bitflag_value_keeps_the_raw_value() {
        let made: Result<PlainPermValue, u8> = PlainPermValue::try_make(4);
        assert_eq!(made.err(), Some(4));
    }

    #[test]
    fn try_into_keeps_the_unit_error_with_error_set() {
        let delay = Delay::try_make(300).unwrap();
        let narrowed: Result<u8, ()> = delay.try_into_u8();
        assert_eq!(narrowed, Err(()));
    }
}

/// The traits a generated error derives.
#[cfg(test)]
mod derives {
    use super::*;

    #[test]
    fn zero_sized_error_has_no_hash() {
        assert_not_impl!(DelayParseError: core::hash::Hash);
    }
}

#[cfg(all(test, feature = "nightly"))]
mod nightly {
    use super::*;

    #[test]
    fn const_operator_reports_an_invalid_result() {
        assert_eq!(CONST_SCORE_SUM.err(), Some(ConstScoreError::Invalid(120)));
    }
}
