use typekin::facet::Typekin;
use typekin::prelude::*;

use crate::fx_facet_int::*;
use crate::*;

#[cfg(test)]
mod forwards {
    use super::*;

    #[test]
    fn valid_result_builds() {
        let (lhs, rhs) =
            (Load::try_make(500).unwrap(), Load::try_make(400).unwrap());
        let sum = CoreWrapping::wrapping_add(lhs, rhs);
        assert_eq!(sum.raw(), 900, "{lhs:?} + {rhs:?}");
    }

    #[test]
    #[should_panic(expected = "Load: operation result not in 1..=1000")]
    fn invalid_result_panics_with_the_result_message() {
        let (lhs, rhs) =
            (Load::try_make(600).unwrap(), Load::try_make(600).unwrap());
        let _ = CoreWrapping::wrapping_add(lhs, rhs);
    }

    #[test]
    fn raw_result_passes_through() {
        let load = Load::try_make(7).unwrap();
        assert_eq!(CoreBits::count_ones(load), 3, "{load:?}");
    }

    #[test]
    fn generated_checked_form_rejects_an_invalid_result() {
        let (lhs, small, large) = (
            Load::try_make(600).unwrap(),
            Load::try_make(300).unwrap(),
            Load::try_make(600).unwrap(),
        );
        let sum = CoreWrapping::checked_wrapping_add(lhs, small);
        assert_eq!(sum.map(Load::raw), Some(900));
        assert_eq!(CoreWrapping::checked_wrapping_add(lhs, large), None);
    }

    #[test]
    fn generated_checked_form_rejects_where_the_primitive_panics() {
        let (lhs, zero) =
            (Count::try_make(7).unwrap(), Count::try_make(0).unwrap());
        let rem = CoreWrapping::checked_wrapping_rem(lhs, zero);
        assert_eq!(rem, None, "{lhs:?} % 0");
    }

    #[test]
    fn option_result_is_none_for_an_invalid_value() {
        let (small, large) =
            (Load::try_make(300).unwrap(), Load::try_make(600).unwrap());
        let power = <Load as UnsignedCoreMath>::checked_next_power_of_two;
        assert_eq!(power(small).map(Load::raw), Some(512));
        assert_eq!(power(large), None, "{large:?}");
    }

    #[test]
    fn pair_result_validates_its_value() {
        let (lhs, rhs) =
            (Load::try_make(300).unwrap(), Load::try_make(400).unwrap());
        let (sum, overflowed) = CoreOverflowing::overflowing_add(lhs, rhs);
        assert_eq!((sum.raw(), overflowed), (700, false));
    }

    #[test]
    fn associated_function_builds_the_type() {
        let count = Count::try_make(0x1234_5678).unwrap();
        assert_eq!(CoreBytes::from_be(CoreBytes::to_be(count)), count);
    }

    #[test]
    fn closed_row_builds_without_failing() {
        let (lhs, rhs) =
            (Load::try_make(1).unwrap(), Load::try_make(1000).unwrap());
        let middle = CoreMath::midpoint(lhs, rhs);
        assert_eq!(middle.raw(), 500, "{lhs:?} {rhs:?}");
    }

    #[test]
    fn signed_rows_are_the_signed_trait() {
        let offset = Offset::try_make(-5).unwrap();
        is_signed_groups::<Offset>();
        assert!(SignedCoreMath::is_negative(offset), "{offset:?}");
        assert_eq!(SignedCoreMath::abs(offset).raw(), 5);
        assert_eq!(SignedCoreMath::signum(offset).raw(), -1);
    }

    #[test]
    fn unsigned_rows_are_the_unsigned_traits() {
        let load = Load::try_make(512).unwrap();
        is_unsigned_groups::<Load>();
        assert!(UnsignedCoreBits::is_power_of_two(load), "{load:?}");
    }

    #[test]
    fn every_integer_has_the_default_group_traits() {
        is_default_groups::<Load>();
        is_default_groups::<Offset>();
        is_default_groups::<Count>();
    }

    #[test]
    fn opt_in_group_trait_follows_its_flag() {
        is_wrapping::<Load>();
        assert_not_impl!(Offset: CoreWrapping);
        assert_not_impl!(Offset: SignedCoreWrapping);
    }
}

#[cfg(test)]
mod ascii {
    use super::*;

    #[test]
    fn queries_read_the_byte() {
        let (digit, letter) =
            (Byte::try_make(b'7').unwrap(), Byte::try_make(b'q').unwrap());
        is_core_ascii::<Byte>();
        assert!(CoreAscii::is_ascii_digit(digit), "{digit:?}");
        assert!(!CoreAscii::is_ascii_digit(letter), "{letter:?}");
    }

    #[test]
    fn borrowed_argument_compares() {
        let (lower, upper) =
            (Byte::try_make(b'q').unwrap(), Byte::try_make(b'Q').unwrap());
        let equal = CoreAscii::eq_ignore_ascii_case(lower, &upper);
        assert!(equal, "{lower:?} {upper:?}");
    }

    #[test]
    #[should_panic(expected = "Lower: operation result not in 97..=122")]
    fn case_conversion_validates() {
        let letter = Lower::try_make(b'q').unwrap();
        let _ = CoreAscii::to_ascii_uppercase(letter);
    }
}

#[cfg(test)]
mod conversions {
    use super::*;

    #[test]
    fn lossless_conversion_through_the_prelude_and_a_generic_bound() {
        let value = Count::make(u32::MAX);
        assert_eq!(IntoU64::into_u64(value), u64::from(u32::MAX));
        assert_eq!(to_u64(value), u64::from(u32::MAX));
    }

    #[test]
    fn descriptor_and_standard_conversion_supply_the_named_method() {
        fn widen<W: Typekin + Into<u64>>(value: W) -> u64
        where
            W::Conversions: typekin::facet::Supports<u64>,
        {
            return value.into_u64();
        }

        let value = Count::make(u32::MAX);
        assert_eq!(widen(value), u64::from(u32::MAX));
    }

    #[test]
    fn small_unsigned_domain_reaches_every_primitive() {
        #[typekin::limit(domain = ..=100, with = external)]
        struct Percent(u128);

        fn signed<T>(value: T) -> i8
        where
            T: Typekin<Conversions = typekin::facet::conversions::All>
                + Into<i8>,
        {
            return value.into_i8();
        }

        let value = Percent::DOMAIN.max().unwrap();
        assert_eq!(signed(value), 100);
        assert_eq!(value.into_f32(), 100.0);
        assert_eq!(value.into_usize(), 100);
    }

    #[test]
    fn a_custom_set_selects_signed_and_unsigned_targets_by_range() {
        #[typekin::limit(domain = ..=500, with = external)]
        struct Quantity(u128);

        let value = Quantity::DOMAIN.max().unwrap();
        assert_eq!(value.into_u16(), 500);
        assert_eq!(value.into_i16(), 500);
        assert_eq!(value.into_f32(), 500.0);
        assert_not_impl!(Quantity: IntoU8);
        assert_not_impl!(Quantity: IntoI8);
    }

    #[test]
    fn domain_makes_a_wide_raw_type_lossless() {
        #[typekin::limit(domain = ..=255, with = external)]
        struct Octet(u128);

        let value = Octet::DOMAIN.max().unwrap();
        assert_eq!(value.into_u8(), u8::MAX);
        assert_eq!(u8::from(value), u8::MAX);
        assert_eq!(Into::<u8>::into(value), u8::MAX);
    }

    #[test]
    fn integer_to_float_preserves_an_exact_boundary() {
        let value = Count::make(u32::MAX);
        assert_eq!(value.into_f64(), f64::from(u32::MAX));
        assert_no_method!(Count, into_f32);
        assert_not_impl!(Count: IntoF32);
    }

    #[test]
    fn a_domain_wider_than_u8_has_no_lossless_method() {
        assert_no_method!(Load, into_u8);
        assert_not_impl!(Load: IntoU8);
    }

    #[test]
    fn a_user_conversion_does_not_opt_in_to_the_method() {
        #[typekin::integral(with = external, without = into)]
        struct Manual(u16);

        impl From<Manual> for u64 {
            fn from(value: Manual) -> Self {
                return u64::from(value.raw());
            }
        }

        let value = Manual::make(u16::MAX);
        assert_eq!(u64::from(value), u64::from(u16::MAX));
        assert_eq!(Into::<u64>::into(value), u64::from(u16::MAX));
        assert_not_impl!(Manual: IntoU64);
        assert_no_method!(Manual, into_u64);
        let converted = value.try_into_u64();
        assert_eq!(converted, Ok(u64::from(u16::MAX)));
    }

    #[test]
    fn try_into_converts_a_value_that_fits() {
        let load = Load::try_make(200).unwrap();
        assert_eq!(to_u8(load), Ok(200), "{load:?}");
    }

    #[test]
    fn try_into_rejects_a_value_that_does_not_fit() {
        let load = Load::try_make(300).unwrap();
        assert_eq!(to_u8(load), Err(()), "{load:?}");
    }

    #[test]
    fn narrow_domain_converts_every_value() {
        let small = Small::try_make(200).unwrap();
        assert_eq!(TryIntoPrim::try_into_u8(small), Ok(200), "{small:?}");
    }

    #[test]
    fn try_into_trait_uses_the_facet() {
        let (fits, too_large) =
            (Load::try_make(200).unwrap(), Load::try_make(300).unwrap());
        let fits: Result<u8, ()> = fits.try_into();
        let too_large: Result<u8, ()> = too_large.try_into();
        assert_eq!(fits, Ok(200));
        assert_eq!(too_large, Err(()));
    }
}

#[cfg(all(test, target_pointer_width = "64"))]
mod pointer_width_64 {
    use super::*;

    #[test]
    fn a_word_fits_both_pointer_targets() {
        let word = Count::make(u32::MAX);
        assert_eq!(word.into_usize(), u32::MAX as usize);
        assert_eq!(word.into_isize(), u32::MAX as isize);
    }
}

#[cfg(test)]
mod counter {
    use super::*;

    #[test]
    fn next_builds_the_successor() {
        let ticket = Ticket::try_make(1).unwrap();
        is_counter::<Ticket>();
        assert_eq!(Counter::next(ticket).raw(), 2, "{ticket:?}");
    }

    #[test]
    #[should_panic(expected = "Ticket: operation result not in 1..=3")]
    fn next_panics_past_the_domain() {
        let ticket = Ticket::try_make(3).unwrap();
        let _ = Counter::next(ticket);
    }

    #[test]
    fn saturating_next_stays_at_the_domain_end() {
        let ticket = Ticket::try_make(3).unwrap();
        assert_eq!(Counter::saturating_next(ticket), ticket);
    }

    #[test]
    fn checked_next_is_none_at_the_domain_end() {
        let (first, last) =
            (Ticket::try_make(1).unwrap(), Ticket::try_make(3).unwrap());
        assert_eq!(Counter::checked_next(first).map(Ticket::raw), Some(2));
        assert_eq!(Counter::checked_next(last), None, "{last:?}");
    }

    #[test]
    #[should_panic(expected = "Serial: arithmetic overflow")]
    fn next_panics_on_overflow() {
        let serial = Serial::try_make(u8::MAX).unwrap();
        let _ = Counter::next(serial);
    }

    #[test]
    fn proven_counter_steps_and_saturates() {
        let (before, last) = (
            Serial::try_make(254).unwrap(),
            Serial::try_make(u8::MAX).unwrap(),
        );
        assert_eq!(Counter::next(before), last);
        assert_eq!(Counter::saturating_next(last), last);
        assert_eq!(Counter::checked_next(last), None, "{last:?}");
    }
}

/// Where the facet crate's default bodies are not the type's: the forwards
/// stay inherent.
#[cfg(test)]
mod inline {
    use super::*;

    #[test]
    fn checked_forwards_stay_inline() {
        let load = CheckedLoad::try_make(7).unwrap();
        assert_not_impl!(CheckedLoad: CoreBits);
        assert_eq!(CheckedLoad::count_ones(load), 3, "{load:?}");
    }
}

#[cfg(test)]
mod extremes {
    use super::*;

    #[test]
    fn publishes_the_accepted_domain_with_facet() {
        let domain = Load::DOMAIN;

        assert_eq!(domain.min().unwrap().raw(), 1);
        assert_eq!(domain.max().unwrap().raw(), 1000);
        assert_eq!(domain.domain_dsl(), Some("1..=1000"));
    }
}

/// Without the facet crate's traits in scope: what remains inherent.
#[cfg(test)]
mod inherent {
    use crate::fx_facet_int::*;
    use crate::*;

    #[test]
    fn standard_conversion_needs_no_facet_import() {
        let value = Count::make(u32::MAX);
        assert_eq!(u64::from(value), u64::from(u32::MAX));
        assert_eq!(Into::<u64>::into(value), u64::from(u32::MAX));
    }

    #[test]
    fn non_const_ascii_escape_needs_its_trait() {
        assert_no_method!(Byte, escape_ascii);
    }
}

/// Without the facet crate's traits in scope, and without const traits: the
/// `const` methods are inherent.
#[cfg(all(test, not(feature = "nightly")))]
mod stable_inherent {
    use crate::fx_facet_int::*;
    use crate::*;

    #[test]
    fn stable_forwards_are_inherent_and_const() {
        const fn double(load: Load) -> Option<Load> {
            return load.checked_wrapping_add(load);
        }
        const fn ones(load: Load) -> u32 {
            return load.count_ones();
        }
        const fn digit(byte: Byte) -> bool {
            return byte.is_ascii_digit();
        }

        let load = Load::try_make(7).unwrap();
        assert_eq!(ones(load), 3);
        assert_eq!(double(load).map(Load::raw), Some(14));
        assert_eq!(double(Load::try_make(501).unwrap()), None);
        assert!(digit(Byte::make(b'7')));
    }

    #[test]
    fn named_conversions_are_inherent_and_const() {
        const WIDE: u64 = Count::make(u32::MAX).into_u64();
        const fn narrow(load: Load) -> Result<u8, ()> {
            return load.try_into_u8();
        }

        assert_eq!(WIDE, u64::from(u32::MAX));
        assert_eq!(narrow(Load::try_make(256).unwrap()), Err(()));
    }

    #[test]
    fn counter_methods_are_inherent_and_const() {
        const SECOND: Ticket = Ticket::FIRST.next();
        const LAST: Ticket = SECOND.next();
        const PAST: Option<Ticket> = LAST.checked_next();
        const CAPPED: Ticket = LAST.saturating_next();

        assert_eq!(SECOND.raw(), 2);
        assert_eq!(PAST, None);
        assert_eq!(CAPPED.raw(), 3);
    }
}

/// With the feature `nightly` the facet crate's traits are `const`, so the
/// shared methods work in constants.
#[cfg(all(test, feature = "nightly"))]
mod nightly {
    use super::*;

    #[test]
    fn facet_forwards_are_const() {
        const fn ones(load: Load) -> u32 {
            return load.count_ones();
        }
        const fn narrow(load: Load) -> Result<u8, ()> {
            return load.try_into_u8();
        }

        assert_eq!(ones(Load::try_make(7).unwrap()), 3);
        assert_eq!(narrow(Load::try_make(256).unwrap()), Err(()));
    }

    #[test]
    fn counter_methods_are_const() {
        const SECOND: Ticket = Ticket::FIRST.next();
        const PAST: Option<Ticket> = SECOND.next().checked_next();

        assert_eq!(SECOND.raw(), 2);
        assert_eq!(PAST, None);
    }
}
