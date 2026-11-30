use core::cmp::Ordering;
use core::num::FpCategory;

use crate::fx_rt_num::*;

#[cfg(test)]
mod integers {
    use super::*;

    #[test]
    fn forward_calls_the_primitive_function() {
        let value = 0b1011_u16;
        assert_eq!(count_ones(value), 3, "{value}");
    }

    #[test]
    fn forward_keeps_the_primitive_arithmetic() {
        let value = u8::MAX;
        assert_eq!(wrapping_add(value, 2), 1, "{value}");
    }

    #[test]
    fn checked_operator_reports_overflow() {
        let value = 250_u8;
        assert_eq!(checked_add(value, 5), Some(255), "{value}");
        assert_eq!(checked_add(value, 6), None, "{value}");
    }

    #[test]
    fn one_steps_to_the_successor() {
        let value = i64::MAX - 1;
        assert_eq!(successor(value), Some(i64::MAX), "{value}");
        assert_eq!(successor(i64::MAX), None);
    }

    #[test]
    fn bounds_are_the_primitive_constants() {
        assert_eq!(bounds::<i16>(), (i16::MIN, i16::MAX));
        assert_eq!(bounds::<usize>(), (usize::MIN, usize::MAX));
    }

    #[test]
    fn bytes_have_the_primitive_width() {
        let bytes = [
            0x12,
            0x34,
            0x56,
            0x78,
        ];
        assert_eq!(from_be_bytes::<u32>(bytes), 0x1234_5678);
    }

    #[test]
    fn signed_forward_returns_the_unsigned_type() {
        let value = i8::MIN;
        assert_eq!(unsigned_abs(value), 128_u8, "{value}");
    }

    #[test]
    fn unsigned_forward_is_only_on_unsigned_integers() {
        let value = 64_u128;
        assert!(is_power_of_two(value), "{value}");
        assert!(!is_power_of_two(value + 1), "{value}");
    }

    #[test]
    fn non_const_forward_has_its_own_trait() {
        let value = u32::MAX;
        assert_eq!(carrying_add(value, 1, true), (1, true), "{value}");
    }
}

#[cfg(test)]
mod floats {
    use super::*;

    #[test]
    fn forward_calls_the_primitive_function() {
        let value = f64::MIN_POSITIVE / 2.0;
        assert_eq!(classify(value), FpCategory::Subnormal, "{value}");
    }

    #[test]
    fn non_const_forward_takes_references() {
        let (negative, positive) = (-0.0_f32, 0.0_f32);
        assert_eq!(total_cmp(negative, positive), Ordering::Less);
    }

    #[test]
    fn constants_are_the_primitive_constants() {
        assert_eq!(mantissa_digits::<f32>(), f32::MANTISSA_DIGITS);
        assert_eq!(mantissa_digits::<f64>(), f64::MANTISSA_DIGITS);
    }
}

#[cfg(test)]
mod ascii {
    use super::*;

    #[test]
    fn case_conversion_calls_the_reference_method() {
        let byte = b'q';
        assert_eq!(uppercase(byte), b'Q', "{byte}");
    }

    #[test]
    fn comparison_ignores_case() {
        let (lower, upper) = (b'k', b'K');
        assert!(same_ignoring_case(lower, upper));
    }

    #[test]
    fn escape_is_an_iterator() {
        let byte = b'\n';
        assert_eq!(escaped_len(byte), 2, "{byte}");
    }
}

#[cfg(test)]
mod conversions {
    use super::*;

    #[test]
    fn narrowing_accepts_a_value_that_fits() {
        let value = 255_u16;
        assert_eq!(as_u8(value), Ok(255), "{value}");
    }

    #[test]
    fn narrowing_rejects_a_value_that_does_not_fit() {
        let value = 256_u16;
        assert_eq!(as_u8(value), Err(()), "{value}");
    }

    #[test]
    fn sign_change_rejects_a_negative_value() {
        let value = -1_i8;
        assert_eq!(as_u32(value), Err(()), "{value}");
    }

    #[test]
    fn widening_is_exact() {
        let value = u8::MAX;
        assert_eq!(as_u32(value), Ok(255), "{value}");
    }

    #[test]
    fn float_to_integer_accepts_a_whole_value() {
        let value = 3.0_f64;
        assert_eq!(as_u32(value), Ok(3), "{value}");
    }

    #[test]
    fn float_to_integer_rejects_a_fraction() {
        let value = 3.5_f64;
        assert_eq!(as_u32(value), Err(()), "{value}");
    }

    #[test]
    fn float_to_integer_rejects_a_value_past_the_maximum() {
        let value = 4_294_967_296.0_f64;
        assert_eq!(as_u32(value), Err(()), "{value}");
    }

    #[test]
    fn integer_to_float_rejects_a_value_that_rounds() {
        let value = u64::MAX;
        assert_eq!(as_f64(value), Err(()), "{value}");
    }

    #[test]
    fn integer_to_float_accepts_an_exact_value() {
        let value = 1_u64 << 53;
        assert_eq!(as_f64(value), Ok(9_007_199_254_740_992.0), "{value}");
    }

    #[test]
    fn float_narrowing_keeps_nan() {
        let value = f64::NAN;
        assert!(as_f32(value).is_ok_and(f32::is_nan), "{value}");
    }

    #[test]
    fn float_narrowing_rejects_a_value_that_rounds() {
        let value = 0.1_f64;
        assert_eq!(as_f32(value), Err(()), "{value}");
    }
}
