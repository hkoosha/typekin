//! The domain expression language as a consumer sees it: membership,
//! inferred `NonZero` storage, and differential checks against the condition
//! as written.

use core::mem::size_of;

use typekin::prelude::*;

use crate::fx_domain::*;
use crate::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_panics;

    #[test]
    fn worked_example_membership() {
        let in_first_range = 7;
        let excluded_value = 10;
        let divisible = 9;
        let in_gap = 50;
        let in_open_range = 88;

        assert_eq!(Code::try_make(in_first_range).map(Code::raw), Ok(7));
        assert_eq!(Code::try_make(excluded_value).map(Code::raw), Err(10));
        assert_eq!(Code::try_make(divisible).map(Code::raw), Err(9));
        assert_eq!(Code::try_make(in_gap).map(Code::raw), Err(50));
        assert_eq!(Code::try_make(in_open_range).map(Code::raw), Ok(88));
    }

    #[test]
    fn worked_example_infers_non_zero_storage() {
        assert_eq!(size_of::<Option<Code>>(), size_of::<Code>());
    }

    #[test]
    fn signed_domain_with_not_divisible_infers_non_zero_storage() {
        assert_eq!(size_of::<Option<SignedCode>>(), size_of::<SignedCode>());
        assert_eq!(SignedCode::try_make(-4).map(SignedCode::raw), Ok(-4));
        assert_eq!(SignedCode::try_make(-3), Err(-3));
        assert_eq!(SignedCode::try_make(0), Err(0));
    }

    #[test]
    #[should_panic(
        expected = "SignedCode: value not in (-5..12 | 87..) & !{10} & !mul(3)"
    )]
    fn non_zero_storage_panics_on_zero_with_the_validation_message() {
        let zero = 0;

        let _ = SignedCode::of(zero);
    }

    #[test]
    fn not_equal_zero_infers_non_zero_storage() {
        assert_eq!(size_of::<Option<NotZero>>(), size_of::<NotZero>());
        assert_eq!(NotZero::try_make(0), Err(0));
    }

    #[test]
    fn is_positive_infers_non_zero_storage() {
        assert_eq!(size_of::<Option<Positive>>(), size_of::<Positive>());
        assert_eq!(Positive::try_make(0), Err(0));
        assert_eq!(Positive::try_make(-1), Err(-1));
    }

    #[test]
    fn zero_admitting_domain_keeps_primitive_storage() {
        assert_eq!(size_of::<Option<EvenOrBand>>(), 2);
    }

    #[test]
    fn lens_multiple_domain_admitting_zero_keeps_primitive_storage() {
        let zero = 0;
        let zero_result = OffThree::try_make(zero).map(OffThree::raw);

        assert_eq!(zero_result, Ok(zero), "{zero}");
        assert_eq!(size_of::<OffThree>(), size_of::<u8>());
        assert_eq!(size_of::<Option<OffThree>>(), 2);
    }

    #[test]
    fn per_width_domain_matches_the_target_width() {
        let maximum = 65_535;
        let above = 65_536;

        assert_eq!(
            AtMostU16::try_make(maximum).map(AtMostU16::raw),
            Ok(maximum)
        );
        assert_eq!(AtMostU16::try_make(above), Err(above));
    }

    #[test]
    fn worked_example_matches_written_condition_on_u16_range() {
        let written = |it: u32| {
            return ((1..12).contains(&it) || it >= 87)
                && it != 10
                && it % 3 != 0;
        };
        for raw in 0..=u32::from(u16::MAX) {
            assert_eq!(Code::try_make(raw).is_ok(), written(raw), "{raw}");
        }
    }

    #[test]
    fn ilog2_matches_written_condition_exhaustively() {
        let written = |it: u16| {
            it.checked_ilog2().is_some_and(|it| (3..=5).contains(&it))
        };
        for raw in 0..=u16::MAX {
            let actual = Magnitude::try_make(raw).is_ok();
            assert_eq!(actual, written(raw), "{raw}");
        }
    }

    #[test]
    fn ilog2_domain_publishes_its_value_bounds() {
        assert_eq!(Magnitude::DOMAIN.min().unwrap().raw(), 8);
        assert_eq!(Magnitude::DOMAIN.max().unwrap().raw(), 63);
    }

    #[test]
    fn ilog2_not_in_admits_zero() {
        let zero = 0;
        let one = 1;

        assert!(NotOne::try_make(zero).is_ok(), "{zero}");
        assert!(NotOne::try_make(one).is_err(), "{one}");
    }

    #[test]
    fn ilog2_not_in_a_range_complements_in_exhaustively() {
        let written = |it: u8| {
            !it.checked_ilog2().is_some_and(|it| (1..=2).contains(&it))
        };
        for raw in 0..=u8::MAX {
            let actual = OutsideTwoToSeven::try_make(raw).is_ok();
            assert_eq!(actual, written(raw), "{raw}");
        }
    }

    #[test]
    fn ilog2_in_a_set_with_a_complement_rejects_zero() {
        let holes = |it: u32| it != 3 && !(5..=6).contains(&it);
        for raw in 0..=u8::MAX {
            let ilog2 = raw.checked_ilog2();
            let inside = Ilog2WithHoles::try_make(raw).is_ok();
            let outside = NoIlog2WithHoles::try_make(raw).is_ok();
            let any = AnyIlog2::try_make(raw).is_ok();

            assert_eq!(inside, ilog2.is_some_and(holes), "{raw}");
            assert_eq!(outside, !inside, "{raw}");
            assert_eq!(any, ilog2.is_some(), "{raw}");
        }
        assert_eq!(size_of::<Option<Ilog2WithHoles>>(), 1);
    }

    #[test]
    fn even_or_band_matches_written_condition_exhaustively() {
        let written = |it: u8| it % 2 == 0 || (100..=200).contains(&it);
        for raw in 0..=u8::MAX {
            assert_eq!(
                EvenOrBand::try_make(raw).is_ok(),
                written(raw),
                "{raw}"
            );
        }
    }

    #[test]
    fn small_not_seven_matches_written_condition_exhaustively() {
        let written = |it: i8| it.unsigned_abs() <= 100 && it % 7 != 0;
        for raw in i8::MIN..=i8::MAX {
            let actual = SmallNotSeven::try_make(raw).is_ok();
            assert_eq!(actual, written(raw), "{raw}");
        }
    }

    #[test]
    fn bits_matches_written_condition_exhaustively() {
        let written = |it: u8| it.count_ones() == 1 || it.rem_euclid(16) == 3;
        for raw in 0..=u8::MAX {
            assert_eq!(Bits::try_make(raw).is_ok(), written(raw), "{raw}");
        }
    }

    #[test]
    fn unsorted_union_matches_written_condition_exhaustively() {
        let written = |it: u16| (8..10).contains(&it) || (2..=4).contains(&it);
        for raw in 0..=u16::MAX {
            assert_eq!(Unsorted::try_make(raw).is_ok(), written(raw), "{raw}");
        }
    }

    #[test]
    fn overlapping_union_matches_written_condition_exhaustively() {
        let written = |it: u16| (1..5).contains(&it) || (3..10).contains(&it);
        for raw in 0..=u16::MAX {
            let actual = Overlapping::try_make(raw).is_ok();
            assert_eq!(actual, written(raw), "{raw}");
        }
    }

    #[test]
    fn and_binds_tighter_than_or() {
        let below_or = 3;
        let inside_and = 15;
        let above_and = 25;
        let below_or_result = AndOverOr::try_make(below_or).map(AndOverOr::raw);
        let inside_and_result =
            AndOverOr::try_make(inside_and).map(AndOverOr::raw);
        let above_and_result =
            AndOverOr::try_make(above_and).map(AndOverOr::raw);

        assert_eq!(below_or_result, Ok(below_or), "{below_or}");
        assert_eq!(inside_and_result, Ok(inside_and), "{inside_and}");
        assert_eq!(above_and_result, Err(above_and), "{above_and}");
    }

    #[test]
    fn parentheses_group_conditions() {
        let below = 3;
        let above = 25;
        let below_result = GroupedOr::try_make(below).map(GroupedOr::raw);
        let above_result = GroupedOr::try_make(above).map(GroupedOr::raw);

        assert_eq!(below_result, Ok(below), "{below}");
        assert_eq!(above_result, Err(above), "{above}");
    }

    #[test]
    fn negated_group_inverts_membership() {
        let inside = 4;
        let outside = 7;
        let inside_result = OutsideBand::try_make(inside).map(OutsideBand::raw);
        let outside_result =
            OutsideBand::try_make(outside).map(OutsideBand::raw);

        assert_eq!(inside_result, Err(inside), "{inside}");
        assert_eq!(outside_result, Ok(outside), "{outside}");
    }

    #[test]
    fn negated_predicate_inverts_membership() {
        let power = 8;
        let other = 6;
        let power_result =
            NotPowerOfTwo::try_make(power).map(NotPowerOfTwo::raw);
        let other_result =
            NotPowerOfTwo::try_make(other).map(NotPowerOfTwo::raw);

        assert_eq!(power_result, Err(power), "{power}");
        assert_eq!(other_result, Ok(other), "{other}");
    }

    #[test]
    fn range_to_a_negative_constant_excludes_it() {
        let below = -6;
        let at = -5;
        let below_result =
            BelowMinusFive::try_make(below).map(BelowMinusFive::raw);
        let at_result = BelowMinusFive::try_make(at).map(BelowMinusFive::raw);

        assert_eq!(below_result, Ok(below), "{below}");
        assert_eq!(at_result, Err(at), "{at}");
    }

    #[test]
    fn open_range_before_or_is_a_range() {
        let open = 100;
        let one = 1;
        let gap = 2;
        let open_result = OneOrHigh::try_make(open).map(OneOrHigh::raw);
        let one_result = OneOrHigh::try_make(one).map(OneOrHigh::raw);
        let gap_result = OneOrHigh::try_make(gap).map(OneOrHigh::raw);

        assert_eq!(open_result, Ok(open), "{open}");
        assert_eq!(one_result, Ok(one), "{one}");
        assert_eq!(gap_result, Err(gap), "{gap}");
    }

    #[test]
    fn not_equal_to_a_negative_constant_excludes_it() {
        let excluded = -5;
        let other = 5;
        let excluded_result =
            NotMinusFive::try_make(excluded).map(NotMinusFive::raw);
        let other_result = NotMinusFive::try_make(other).map(NotMinusFive::raw);

        assert_eq!(excluded_result, Err(excluded), "{excluded}");
        assert_eq!(other_result, Ok(other), "{other}");
    }

    #[test]
    fn grouped_range_is_the_range() {
        let inside = 2;
        let end = 5;
        let inside_result =
            GroupedRange::try_make(inside).map(GroupedRange::raw);
        let end_result = GroupedRange::try_make(end).map(GroupedRange::raw);

        assert_eq!(inside_result, Ok(inside), "{inside}");
        assert_eq!(end_result, Err(end), "{end}");
    }

    #[test]
    fn lens_with_in_range_tests_the_function_result() {
        let negative = -3;
        let small = 1;
        let negative_result = AbsBand::try_make(negative).map(AbsBand::raw);
        let small_result = AbsBand::try_make(small).map(AbsBand::raw);

        assert_eq!(negative_result, Ok(negative), "{negative}");
        assert_eq!(small_result, Err(small), "{small}");
    }

    #[test]
    fn bound_above_some_pointer_widths_holds_at_the_host_s() {
        let zero = 0;
        let last = 70_000;
        let end = 70_001;
        let zero_result = PointerLimit::try_make(zero).map(PointerLimit::raw);
        let last_result = PointerLimit::try_make(last).map(PointerLimit::raw);
        let end_result = PointerLimit::try_make(end).map(PointerLimit::raw);

        assert_eq!(zero_result, Ok(zero), "{zero}");
        assert_eq!(last_result, Ok(last), "{last}");
        assert_eq!(end_result, Err(end), "{end}");
    }

    #[test]
    fn single_set_bit_infers_non_zero_storage() {
        let zero = 0;
        let bit = 4;
        let zero_result = SingleBit::try_make(zero).map(SingleBit::raw);
        let bit_result = SingleBit::try_make(bit).map(SingleBit::raw);

        assert_eq!(size_of::<Option<SingleBit>>(), size_of::<SingleBit>());
        assert_eq!(zero_result, Err(zero), "{zero}");
        assert_eq!(bit_result, Ok(bit), "{bit}");
    }

    #[test]
    fn count_zeros_counts_at_the_target_width() {
        let zero = 0;
        let sixteen_zeros = usize::MAX >> 16;
        let zero_result = SixteenZeros::try_make(zero).map(SixteenZeros::raw);
        let sixteen_zeros_result =
            SixteenZeros::try_make(sixteen_zeros).map(SixteenZeros::raw);

        assert_eq!(zero_result, Err(zero), "{zero}");
        assert_eq!(sixteen_zeros_result, Ok(sixteen_zeros), "{sixteen_zeros}");
    }

    #[test]
    fn proven_operations_give_the_primitive_results() {
        let hundred = ProvenPercent::try_make(100);
        let three = ProvenPercent::try_make(3);
        let seven = 7u8;
        assert!(hundred.is_ok() && three.is_ok());
        let hundred = hundred.unwrap();
        let three = three.unwrap();

        assert_eq!((hundred / three).raw(), 33, "{hundred:?} / {three:?}");
        assert_eq!((hundred / seven).raw(), 14, "{hundred:?} / {seven}");
        assert_eq!((hundred % three).raw(), 1, "{hundred:?} % {three:?}");
        assert_eq!(hundred.midpoint(three).raw(), 51, "{hundred:?}");
        assert_eq!(hundred.isqrt().raw(), 10, "{hundred:?}");
    }

    #[test]
    fn negation_of_a_symmetric_domain_is_proven() {
        let three = Triple::try_make(3);
        assert!(three.is_ok());
        let three = three.unwrap();

        assert_eq!((-three).raw(), -3, "{three:?}");
    }

    #[test]
    fn division_in_a_lens_domain_is_proven() {
        let low = Spread::try_make(-1000);
        let seven = Spread::try_make(7);
        assert!(low.is_ok() && seven.is_ok());
        let low = low.unwrap();
        let seven = seven.unwrap();

        assert_eq!((low / seven).raw(), -142, "{low:?} / {seven:?}");
        assert_eq!((low % seven).raw(), -6, "{low:?} % {seven:?}");
    }

    #[test]
    fn isqrt_around_a_hole_is_proven() {
        let hundred = HoledPercent::try_make(100);
        let below = HoledPercent::try_make(49);
        assert!(hundred.is_ok() && below.is_ok());
        let hundred = hundred.unwrap();
        let below = below.unwrap();

        assert_eq!(hundred.isqrt().raw(), 10, "{hundred:?}");
        assert_eq!(below.isqrt().raw(), 7, "{below:?}");
    }

    #[test]
    fn multiples_stay_multiples_under_checked_arithmetic() {
        let large = CheckedTriple::try_make(252);
        let three = CheckedTriple::try_make(3);
        let six = CheckedTriple::try_make(6);
        assert!(large.is_ok() && three.is_ok() && six.is_ok());
        let large = large.unwrap();
        let three = three.unwrap();
        let six = six.unwrap();

        assert_eq!((large + three).raw(), 255, "{large:?} + {three:?}");
        assert_eq!((six - three).raw(), 3, "{six:?} - {three:?}");
        assert_eq!(six.strict_mul(three).raw(), 18, "{six:?} * {three:?}");
        assert_panics(move || large + six);
    }

    #[test]
    fn power_of_two_multiples_survive_wrapping() {
        let large = Quad::try_make(252);
        let eight = Quad::try_make(8);
        assert!(large.is_ok() && eight.is_ok());
        let large = large.unwrap();
        let eight = eight.unwrap();

        assert_eq!(large.wrapping_add(eight).raw(), 4, "{large:?}");
        assert_eq!(eight.wrapping_sub(large).raw(), 12, "{eight:?}");
        assert_eq!(large.wrapping_mul(eight).raw(), 224, "{large:?}");
    }

    #[test]
    fn bit_operations_keep_low_bits_clear() {
        let left = Sixteenths::try_make(0x30);
        let right = Sixteenths::try_make(0x50);
        assert!(left.is_ok() && right.is_ok());
        let left = left.unwrap();
        let right = right.unwrap();

        assert_eq!((left & right).raw(), 0x10, "{left:?} & {right:?}");
        assert_eq!((left | right).raw(), 0x70, "{left:?} | {right:?}");
        assert_eq!((left ^ right).raw(), 0x60, "{left:?} ^ {right:?}");
        assert_eq!((left << 2).raw(), 0xC0, "{left:?} << 2");
    }

    #[test]
    fn products_of_a_domain_over_the_proof_work_are_proven() {
        let zero = SparseHigh::try_make(0);
        let large = SparseHigh::try_make(17);
        assert!(zero.is_ok() && large.is_ok());
        let zero = zero.unwrap();
        let large = large.unwrap();

        assert_eq!(large.strict_mul(zero).raw(), 0, "{large:?} * {zero:?}");
        assert_panics(move || large.strict_mul(large));
    }

    #[test]
    fn callback_validates_an_otherwise_proven_division() {
        let four = EvenPercent::try_make(4);
        let six = EvenPercent::try_make(6);
        let two = EvenPercent::try_make(2);
        assert!(four.is_ok() && six.is_ok() && two.is_ok());
        let four = four.unwrap();
        let six = six.unwrap();
        let two = two.unwrap();

        assert_eq!((four / two).raw(), 2, "{four:?} / {two:?}");
        assert_panics(move || six / two);
    }

    #[test]
    fn primitive_bitor_validates_beside_a_same_type_proof() {
        let low = SplitPort::try_make(1);
        let high = SplitPort::try_make(49_152);
        let outside = 2_048u16;
        assert!(low.is_ok() && high.is_ok());
        let low = low.unwrap();
        let high = high.unwrap();

        assert_eq!((low | high).raw(), 49_153, "{low:?} | {high:?}");
        assert_panics(move || low | outside);
    }
}

/// Operations under your own functions, which the compiler decides by trying
/// every value (ADR 0005).
#[cfg(test)]
mod enumeration {
    use super::*;
    use crate::assert_panics;

    #[test]
    fn enumeration_accepts_operations_closed_over_a_callback() {
        let large = EnumeratedEven::try_make(100);
        let six = EnumeratedEven::try_make(6);
        assert!(large.is_ok() && six.is_ok());
        let large = large.unwrap();
        let six = six.unwrap();

        assert_eq!((large + six).raw(), 106, "{large:?} + {six:?}");
        assert_eq!((large - six).raw(), 94, "{large:?} - {six:?}");
        assert_eq!((six * six).raw(), 36, "{six:?} * {six:?}");
        assert_eq!((large << 1).raw(), 200, "{large:?} << 1");
    }

    #[test]
    fn enumeration_accepts_a_primitive_right_hand_side() {
        let six = EnumeratedEven::try_make(6);
        let mask = 0b111u8;
        assert!(six.is_ok());
        let six = six.unwrap();

        assert_eq!((six & mask).raw(), 6, "{six:?} & {mask}");
        assert_eq!((six & six).raw(), 6, "{six:?} & {six:?}");
    }

    #[test]
    fn enumeration_accepts_signed_and_unary_operations() {
        let low = EnumeratedOdd::try_make(-127);
        let three = EnumeratedOdd::try_make(3);
        assert!(low.is_ok() && three.is_ok());
        let low = low.unwrap();
        let three = three.unwrap();

        assert_eq!((three * three).raw(), 9, "{three:?} * {three:?}");
        assert_eq!((-low).raw(), 127, "-{low:?}");
    }

    #[test]
    fn enumeration_accepts_checked_arithmetic() {
        let hundred = EnumeratedLarge::try_make(100);
        let large = EnumeratedLarge::try_make(200);
        assert!(hundred.is_ok() && large.is_ok());
        let hundred = hundred.unwrap();
        let large = large.unwrap();

        assert_eq!((hundred + hundred).raw(), 200, "{hundred:?} + {hundred:?}");
        assert_eq!(
            hundred.checked_add(large).map(EnumeratedLarge::raw),
            None,
            "{hundred:?} + {large:?}"
        );
        assert_panics(move || hundred + large);
    }

    #[test]
    fn enumeration_proves_a_generic_type() {
        let six = EnumeratedTagged::<u32>::try_make(6);
        let mask = 0b100u8;
        assert!(six.is_ok());
        let six = six.unwrap();

        assert_eq!((six & mask).raw(), 4, "{six:?} & {mask}");
    }

    #[test]
    fn enumeration_proves_a_wider_signed_type_with_few_values() {
        let low = EnumeratedTens::try_make(-1000);
        let thirty = EnumeratedTens::try_make(30);
        assert!(low.is_ok() && thirty.is_ok());
        assert!(EnumeratedTens::try_make(150).is_err());
        let low = low.unwrap();
        let thirty = thirty.unwrap();

        assert_eq!((-low).raw(), 1000, "-{low:?}");
        assert_eq!((-thirty).raw(), -30, "-{thirty:?}");
    }

    #[test]
    fn enumeration_proves_a_wider_unsigned_type_with_few_values() {
        let top = EnumeratedEvenWord::try_make(254);
        let six = EnumeratedEvenWord::try_make(6);
        let zero = EnumeratedEvenWord::try_make(0);
        assert!(top.is_ok() && six.is_ok() && zero.is_ok());
        assert!(EnumeratedEvenWord::try_make(256).is_err());
        let top = top.unwrap();
        let six = six.unwrap();
        let zero = zero.unwrap();

        assert_eq!((top & six).raw(), 6, "{top:?} & {six:?}");
        assert_eq!((top % six).raw(), 2, "{top:?} % {six:?}");
        assert_panics(move || top % zero);
    }
}

/// Whether an operation under your own function skips its check. The operand is
/// outside the domain, so only a check can notice it: the ordinary one, or the
/// one that debug builds keep for a result that needs none.
#[cfg(all(test, debug_assertions))]
mod enumeration_skips_validation {
    use super::*;
    use crate::fx_messages::panic_message;

    const VIOLATED: &str = "typekin closure proof violated";

    fn outside() -> EnumeratedEven {
        // SAFETY: the type stores a plain `u8`, so 1 is a valid bit pattern. Its
        // domain is every `u8` except for the function, so no `unsafe` code of
        // the type assumes more.
        return unsafe { core::mem::transmute::<u8, EnumeratedEven>(1) };
    }

    fn unproven_outside() -> UnprovenEven {
        // SAFETY: as in `outside`.
        return unsafe { core::mem::transmute::<u8, UnprovenEven>(1) };
    }

    #[test]
    fn closed_operator_skips_the_check() {
        let two = EnumeratedEven::try_make(2).unwrap();

        let message = panic_message(|| {
            let _ = outside() + two;
        });

        assert_eq!(message, VIOLATED);
    }

    #[test]
    fn closed_operator_with_a_primitive_skips_the_check() {
        let mask = 3u8;

        let message = panic_message(|| {
            let _ = outside() & mask;
        });

        assert_eq!(message, VIOLATED, "{mask}");
    }

    #[test]
    fn closed_shift_skips_the_check() {
        let message = panic_message(|| {
            let _ = outside() << 0;
        });

        assert_eq!(message, VIOLATED);
    }

    #[test]
    fn closed_checked_form_skips_the_check() {
        let two = EnumeratedEven::try_make(2).unwrap();

        let message = panic_message(|| {
            let _ = outside().checked_add(two);
        });

        assert_eq!(message, VIOLATED);
    }

    #[test]
    fn closed_method_skips_the_check() {
        let two = EnumeratedEven::try_make(2).unwrap();

        let message = panic_message(|| {
            let _ = outside().wrapping_add(two);
        });

        assert_eq!(message, VIOLATED);
    }

    #[test]
    fn open_operator_of_the_same_type_is_validated() {
        let six = EnumeratedEven::try_make(6).unwrap();
        let two = EnumeratedEven::try_make(2).unwrap();

        let message = panic_message(|| {
            let _ = six / two;
        });

        assert_eq!(message, "EnumeratedEven: value rejected by is_even");
        assert_eq!(six.checked_div(two), None);
    }

    #[test]
    fn open_method_of_the_same_type_is_validated() {
        let zero = EnumeratedEven::try_make(0).unwrap();
        let two = EnumeratedEven::try_make(2).unwrap();

        let message = panic_message(|| {
            let _ = zero.midpoint(two);
        });

        assert_eq!(
            message,
            "EnumeratedEven: operation result rejected by is_even"
        );
    }

    /// `+` is closed for two values of the type, but not for any `u8`.
    #[test]
    fn open_primitive_right_hand_side_is_validated() {
        let two = EnumeratedEven::try_make(2).unwrap();
        let one = 1u8;

        let message = panic_message(|| {
            let _ = two + one;
        });

        assert_eq!(
            message, "EnumeratedEven: value rejected by is_even",
            "{one}"
        );
        assert_eq!(two.checked_add(one), None, "{one}");
    }

    #[test]
    fn opting_out_of_proofs_validates_a_closed_operation() {
        let two = UnprovenEven::try_make(2).unwrap();

        let message = panic_message(|| {
            let _ = unproven_outside() + two;
        });

        assert_eq!(message, "UnprovenEven: value rejected by is_even");
        assert_eq!(unproven_outside().checked_add(two), None);
    }
}
