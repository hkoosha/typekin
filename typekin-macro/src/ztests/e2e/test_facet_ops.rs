use typekin::facet::{
    Arith,
    Sequential,
    op,
};
use typekin::prelude::*;

use crate::fx_facet_ops::*;

#[cfg(test)]
mod primitive {
    use super::*;

    #[test]
    fn same_type_sum_builds() {
        let (lhs, rhs) =
            (Level::try_make(600).unwrap(), Level::try_make(400).unwrap());
        assert_eq!((lhs + rhs).raw(), 1000, "{lhs:?} + {rhs:?}");
    }

    #[test]
    #[should_panic(expected = "Level: value not in ..=1000")]
    fn invalid_sum_panics_with_the_value_message() {
        let (lhs, rhs) =
            (Level::try_make(1000).unwrap(), Level::try_make(1).unwrap());
        let _ = lhs + rhs;
    }

    #[test]
    fn friend_operand_converts_through_the_seal() {
        let (lhs, rhs) = (Level::try_make(990).unwrap(), 5_u8);
        assert_eq!((lhs + rhs).raw(), 995, "{lhs:?} + {rhs}");
    }

    #[test]
    fn own_primitive_operand_is_a_friend() {
        let (lhs, rhs) = (Level::try_make(1).unwrap(), 999_u16);
        assert_eq!((lhs + rhs).raw(), 1000, "{lhs:?} + {rhs}");
    }

    #[test]
    fn assignment_forwards_to_the_operator() {
        let mut level = Level::try_make(10).unwrap();
        let rhs = 5_u8;
        level -= rhs;
        assert_eq!(level.raw(), 5, "{level:?}");
    }

    #[test]
    fn checked_form_rejects_an_invalid_result() {
        let (lhs, small, large) = (Level::try_make(1000).unwrap(), 0_u8, 1_u16);
        assert_eq!(lhs.checked_add(small).map(Level::raw), Some(1000));
        assert_eq!(lhs.checked_add(large), None, "{lhs:?} + {large}");
    }

    #[test]
    fn checked_form_rejects_a_missing_result() {
        let (lhs, zero) = (Level::try_make(7).unwrap(), 0_u8);
        assert_eq!(lhs.checked_div(zero), None, "{lhs:?} / {zero}");
        assert_eq!(Level::checked_rem(lhs, zero), None, "{lhs:?} % {zero}");
    }

    #[test]
    fn checked_all_includes_infallible_but_not_disabled_operators() {
        #[typekin::wrapping(with = [external, checked_all])]
        struct Cycle(u8);

        let max = Cycle::make(u8::MAX);
        assert_eq!(max.checked_add(Cycle::make(1)).map(Cycle::raw), Some(0));
        assert_eq!(max.checked_not().map(Cycle::raw), Some(0));
        assert_eq!(Cycle::checked_bitor(max, 1_u8), Some(max));
        crate::assert_no_method!(Cycle, checked_neg);
        crate::assert_no_method!(Ring, checked_add);
    }

    #[test]
    #[should_panic(expected = "attempt to subtract with overflow")]
    fn primitive_overflow_follows_overflow_checks() {
        let (lhs, rhs) =
            (Level::try_make(0).unwrap(), Level::try_make(1).unwrap());
        let _ = lhs - rhs;
    }
}

#[cfg(test)]
mod unary_and_shift {
    use super::*;

    #[test]
    fn negation_builds() {
        let offset = Offset::try_make(-100).unwrap();
        assert_eq!((-offset).raw(), 100, "{offset:?}");
    }

    #[test]
    fn shift_builds() {
        let (offset, amount) = (Offset::try_make(3).unwrap(), 2);
        assert_eq!((offset << amount).raw(), 12, "{offset:?} << {amount}");
    }

    #[test]
    #[should_panic(expected = "Offset: value not in -100..=100")]
    fn invalid_shift_panics_with_the_value_message() {
        let (offset, amount) = (Offset::try_make(50).unwrap(), 2);
        let _ = offset << amount;
    }

    #[test]
    fn checked_shift_rejects_an_invalid_result() {
        let (offset, amount) = (Offset::try_make(50).unwrap(), 2);
        assert_eq!(offset.checked_shl(amount), None, "{offset:?} << {amount}");
    }

    #[test]
    fn checked_shifts_reject_the_width() {
        let point = SeqPoint::<Inbound>::make(1);
        assert_eq!(point.checked_shl(31).unwrap().raw(), 1 << 31);
        assert!(point.checked_shl(32).is_none());
        assert!(SeqPoint::checked_shr(point, 32).is_none());
    }

    #[test]
    fn checked_negation_rejects_the_signed_minimum() {
        assert_eq!(SignedSeq::make(i8::MIN).checked_neg(), None);
        let negated = SignedSeq::checked_neg(SignedSeq::make(-1));
        assert_eq!(negated.map(SignedSeq::raw), Some(1));
    }
}

#[cfg(test)]
mod arithmetic {
    use super::*;

    #[test]
    fn wrapping_sum_wraps() {
        let (lhs, rhs) = (Ring::make(250), Ring::make(10));
        assert_eq!((lhs + rhs).raw(), 4, "{lhs:?} + {rhs:?}");
    }

    #[test]
    #[should_panic(expected = "Seq: arithmetic overflow")]
    fn sequential_overflow_panics_with_the_overflow_message() {
        let (lhs, rhs) =
            (Seq::try_make(200).unwrap(), Seq::try_make(100).unwrap());
        let _ = lhs + rhs;
    }

    #[test]
    #[should_panic(expected = "Seq: value not in 1..=200")]
    fn sequential_invalid_result_panics_with_the_value_message() {
        let (lhs, rhs) =
            (Seq::try_make(150).unwrap(), Seq::try_make(100).unwrap());
        let _ = lhs + rhs;
    }

    #[test]
    #[should_panic(expected = "Seq: division by zero")]
    fn sequential_division_by_zero_panics_with_its_message() {
        let (lhs, rhs) = (10u8, 0u8);
        let _ = <Sequential as Arith<Seq, op::Div>>::compute(lhs, rhs);
    }

    #[test]
    #[should_panic(expected = "Seq: division by zero")]
    fn sequential_remainder_by_zero_panics_with_its_message() {
        let (lhs, rhs) = (10u8, 0u8);
        let _ = <Sequential as Arith<Seq, op::Rem>>::compute(lhs, rhs);
    }

    #[test]
    #[should_panic(expected = "SignedSeq: arithmetic overflow")]
    fn sequential_min_over_minus_one_panics_with_the_overflow_message() {
        let (lhs, rhs) = (i8::MIN, -1i8);
        let _ = <Sequential as Arith<SignedSeq, op::Div>>::compute(lhs, rhs);
    }

    #[test]
    fn saturating_sum_stops_at_the_domain_ceiling() {
        let (lhs, rhs) =
            (Clamp::try_make(80).unwrap(), Clamp::try_make(50).unwrap());
        assert_eq!((lhs + rhs).raw(), 90, "{lhs:?} + {rhs:?}");
    }

    #[test]
    fn saturating_difference_stops_at_the_domain_floor() {
        let (lhs, rhs) =
            (Clamp::try_make(20).unwrap(), Clamp::try_make(15).unwrap());
        assert_eq!((lhs - rhs).raw(), 10, "{lhs:?} - {rhs:?}");
    }

    #[test]
    fn float_sum_builds() {
        let (lhs, rhs) = (
            Share::try_make(0.5).unwrap(),
            Share::try_make(0.25).unwrap(),
        );
        assert_eq!((lhs + rhs).raw(), 0.75, "{lhs:?} + {rhs:?}");
    }

    #[test]
    #[should_panic(expected = "Share: value not in")]
    fn float_invalid_sum_panics() {
        let (lhs, rhs) = (
            Share::try_make(0.75).unwrap(),
            Share::try_make(0.5).unwrap(),
        );
        let _ = lhs + rhs;
    }
}

#[cfg(test)]
mod reported {
    use super::*;

    #[test]
    fn valid_result_is_ok() {
        let (lhs, rhs) =
            (Gauge::try_make(60).unwrap(), Gauge::try_make(30).unwrap());
        let sum = lhs + rhs;
        assert_eq!(sum.map(Gauge::raw), Ok(90), "{lhs:?} + {rhs:?}");
    }

    #[test]
    fn invalid_result_reports_its_raw_value() {
        let (lhs, rhs) =
            (Gauge::try_make(60).unwrap(), Gauge::try_make(70).unwrap());
        let sum = lhs + rhs;
        assert_eq!(sum.unwrap_err(), Some(130), "{lhs:?} + {rhs:?}");
    }

    #[test]
    fn overflow_reports_no_value() {
        let (lhs, rhs) =
            (Gauge::try_make(100).unwrap(), Gauge::try_make(100).unwrap());
        let product = lhs * rhs;
        assert_eq!(product.unwrap_err(), None, "{lhs:?} * {rhs:?}");
    }

    #[test]
    fn named_error_holds_the_invalid_value() {
        let (lhs, rhs) =
            (Meter::try_make(60).unwrap(), Meter::try_make(70).unwrap());
        let sum = lhs + rhs;
        assert_eq!(sum.unwrap_err(), MeterError::Invalid(130));
        let checked: Option<Meter> = Meter::checked_add(lhs, rhs);
        assert_eq!(checked, None);
    }

    #[test]
    fn named_error_reports_arithmetic() {
        let (lhs, rhs) =
            (Meter::try_make(100).unwrap(), Meter::try_make(100).unwrap());
        let product = lhs * rhs;
        assert_eq!(product.unwrap_err(), MeterError::Arithmetic);
    }
}

#[cfg(test)]
mod produce {
    use super::*;

    #[test]
    fn raw_result_is_not_validated() {
        let (lhs, rhs) =
            (Mark::try_make(60).unwrap(), Mark::try_make(70).unwrap());
        let sum: u8 = lhs + rhs;
        assert_eq!(sum, 130, "{lhs:?} + {rhs:?}");
        assert_eq!(lhs.checked_add(rhs), Some(130));
    }

    #[test]
    fn callback_receives_the_raw_result() {
        let (lhs, small, large) = (
            Score::try_make(30).unwrap(),
            Score::try_make(10).unwrap(),
            Score::try_make(40).unwrap(),
        );
        let (below, above): (bool, bool) = (lhs + small, lhs + large);
        assert_eq!((below, above), (false, true), "{lhs:?}");
        assert_eq!(Score::checked_add(lhs, small), Some(false));
        assert_eq!(lhs.checked_add(large), Some(true));
    }

    #[test]
    fn reported_operator_preserves_a_generic_callback_output() {
        #[typekin::integral(
            with = external,
            overlay = checked,
            produce = Self::convert(_) -> T,
        )]
        struct Count<T: From<u8>>(u8);

        impl<T: From<u8>> Count<T> {
            fn convert(raw: u8) -> T {
                return T::from(raw);
            }
        }

        let count = Count::<u64>::make(250);
        let step = 5_u8;
        let sum: Result<u64, Option<u8>> = count + step;
        assert_eq!(sum, Ok(255));
        let overflow = count + count;
        assert_eq!(overflow.unwrap_err(), None);
        assert_eq!(count.checked_add(step), Some(255_u64));
    }
}

#[cfg(test)]
mod friends {
    use super::*;

    #[test]
    fn of_builds_from_a_friend() {
        let friend = 7_u8;
        assert_eq!(Level::of(friend).raw(), 7, "{friend}");
    }

    #[test]
    fn custom_primitive_conversion_coexists_with_automatic_sources() {
        #[typekin::integral(with = external, friend = Self::double(u8) -> Math)]
        struct Scaled(u32);

        impl Scaled {
            fn double(value: u8) -> u32 {
                return u32::from(value) * 2;
            }
        }

        let byte = 7_u8;
        let word = 7_u16;
        let value = Scaled::of(word);
        assert_eq!(value.raw(), 7);
        assert_eq!(Scaled::of(byte).raw(), 14);
        assert_eq!((value + byte).raw(), 21);
        assert_eq!(Scaled::of(value).raw(), 7);
    }

    #[test]
    fn checked_construction_keeps_validation_on_a_widening_friend() {
        #[typekin::integral(
            with = external,
            overlay = checked,
            domain = ..=100,
            friend = _(u8) -> Make,
        )]
        struct Percent(u32);

        let invalid = 101_u8;
        let rejected = Percent::try_of(invalid);
        assert_eq!(rejected.unwrap_err(), u32::from(invalid));
        crate::assert_no_associated_fn!(Percent, of);
    }

    #[test]
    fn float_friendship_distinguishes_exact_and_rounding_sources() {
        #[typekin::float(with = external, friend = _(u32) -> Make)]
        struct Sample(f32);

        let exact = u16::MAX;
        let rounded = (1_u32 << 24) + 1;
        assert_eq!(Sample::of(exact).raw(), f32::from(exact));
        assert_eq!(Sample::of(rounded).raw(), 16_777_216.0);
    }

    #[test]
    #[should_panic(expected = "Level: value not in ..=1000")]
    fn of_panics_on_an_invalid_friend() {
        let friend = Big(2000);
        let _ = Level::of(friend);
    }

    #[test]
    fn try_of_reports_the_raw_value() {
        let friend = Big(2000);
        let this = Level::try_of(friend);
        assert_eq!(this.unwrap_err(), 2000);
    }

    #[test]
    fn within_friend_builds() {
        let level = Level::try_make(1000).unwrap();
        assert_eq!(Wide::of(level).raw(), 1000, "{level:?}");
    }

    #[test]
    fn typekin_friend_validates_what_its_source_does_not_imply() {
        let (small, large) =
            (Level::try_make(300).unwrap(), Level::try_make(700).unwrap());
        assert_eq!(Half::try_of(small).map(Half::raw), Ok(300));
        assert_eq!(Half::try_of(large).unwrap_err(), 700, "{large:?}");
    }

    #[test]
    fn text_friend_builds() {
        let source = Source("draft".to_string());
        assert_eq!(Status::of(source).raw(), "draft");
    }

    #[test]
    fn text_friend_rejection_is_reported() {
        let source = Source("deleted".to_string());
        let this = Status::try_of(source);
        assert!(this.is_err(), "{this:?}");
    }

    #[test]
    #[should_panic(expected = "Status: ")]
    fn text_friend_rejection_panics_in_of() {
        let source = Source("deleted".to_string());
        let _ = Status::of(source);
    }

    #[test]
    fn typekin_text_friend_builds() {
        let status = Status::of(Source("published".to_string()));
        assert_eq!(AnyStatus::of(status).raw(), "published");
    }

    #[test]
    fn bitflag_root_combines_flags() {
        let both = Access::Read | Access::Write;
        assert_eq!(both.raw(), 0b11, "{both:?}");
    }

    #[test]
    fn bitflag_root_combines_with_its_bit_friend() {
        let (flag, bits) = (Access::Read, 0b100_u8);
        assert_eq!((flag | bits).raw(), 0b101, "{flag:?} | {bits}");
    }
}

#[cfg(test)]
mod caller_operators {
    use core::marker::PhantomData;
    use core::ops::{
        AddAssign,
        Mul,
        Sub,
        SubAssign,
    };

    use super::*;
    use crate::assert_not_impl;

    #[test]
    fn generated_and_caller_subtraction_keep_their_outputs() {
        let point = SeqPoint::<Inbound>::make(10);
        assert_eq!((point - SeqPoint::make(2)).raw(), 8);
        assert_eq!((point - 3).raw(), 7);
        assert_eq!((point - Step(Box::new(4))).raw(), 6);
        let distance: i64 = point - Other(13, PhantomData);
        assert_eq!(distance, -3);
    }

    #[test]
    fn operand_markers_preserve_lifetimes_const_parameters_and_bounds() {
        #[typekin::integral(with = external, without = self_bit)]
        struct Tagged<'a, T, const N: usize>(u32)
        where
            T: ?Sized + 'a;

        type Label = Tagged<'static, str, 3>;
        let value = Label::make(7);
        let mask = 3_u32;
        assert_eq!((value + value).raw(), 14);
        assert_eq!((value & mask).raw(), 3);
        assert_not_impl!(Label: core::ops::BitAnd<Label>);
    }

    #[test]
    fn generic_checked_add_consumes_friends_and_infers_the_token() {
        let point = SeqPoint::<Inbound>::make(10);
        assert_eq!(point.checked_add(SeqPoint::make(2)).unwrap().raw(), 12);
        assert_eq!(SeqPoint::checked_add(point, 3_u32).unwrap().raw(), 13);
        assert_eq!(point.checked_add(Step(Box::new(4))).unwrap().raw(), 14);
        let overflow = SeqPoint::checked_add(point, Step(Box::new(u32::MAX)));
        assert!(overflow.is_none());
    }

    #[test]
    fn caller_and_generated_assignment_coexist() {
        let mut point = SeqPoint::<Inbound>::make(20);
        point -= SeqPoint::make(2);
        point -= 3;
        point -= Step(Box::new(4));
        point -= Other(5, PhantomData);
        assert_eq!(point.raw(), 6);
    }

    #[test]
    fn caller_add_returning_self_grants_no_assignment() {
        let point = SeqPoint::<Inbound>::make(10) + Other(3, PhantomData);
        assert_eq!(point.raw(), 13);
        assert_not_impl!(SeqPoint<Inbound>: AddAssign<Other<Inbound>>);
    }

    #[test]
    fn make_and_bit_friends_do_not_gain_arithmetic() {
        assert_not_impl!(Level: Sub<Big>);
        assert_not_impl!(Level: core::ops::BitOr<Big>);
        assert_not_impl!(Selective: Sub<Big>);
        assert_eq!((Selective::make(1) | Big(2)).raw(), 3);
    }

    #[test]
    fn disabling_same_type_math_keeps_primitive_math() {
        assert_not_impl!(Selective: Sub<Selective>);
        assert_eq!((Selective::make(10) - 3).raw(), 7);
    }

    #[test]
    fn checked_all_needs_an_eligible_operand() {
        #[typekin::point(with = [external, checked_all], without = self_math)]
        struct Stamp<D>(u32);

        assert_not_impl!(Stamp<()>: Sub<Stamp<()>>);
        assert_not_impl!(Stamp<()>: typekin::facet::Aspects);
        crate::assert_no_method!(Stamp<()>, checked_sub);
    }

    #[test]
    fn a_declared_friend_alone_enables_checked_subtraction() {
        #[typekin::point(
            with = external,
            without = self_math,
            friend = _(u8) -> Math,
        )]
        struct Stamp(u32);

        let start = Stamp::make(10);
        let step = 3_u8;
        assert_not_impl!(Stamp: Sub<Stamp>);
        assert_eq!((start - step).raw(), 7);
        assert_eq!(start.checked_sub(step).map(Stamp::raw), Some(7));
    }

    #[test]
    fn assignments_respect_flags_reporting_and_output() {
        assert_not_impl!(Selective: SubAssign<u16>);
        assert_not_impl!(Gauge: AddAssign<Gauge>);
        assert_not_impl!(Mark: AddAssign<Mark>);
        assert_not_impl!(Score: AddAssign<Score>);
    }

    #[test]
    fn sequential_does_not_gain_multiplication() {
        assert_not_impl!(Seq: Mul<Seq>);
        crate::assert_no_method!(Seq, checked_mul);
    }
}

#[cfg(test)]
mod proof_dispatch {
    use super::*;
    use crate::fx_domain::EnumeratedEvenFacet;

    #[test]
    fn same_type_proof_does_not_skip_friend_validation() {
        let two = EnumeratedEvenFacet::try_make(2).unwrap();
        assert_eq!(two.checked_add(two).map(EnumeratedEvenFacet::raw), Some(4));
        assert_eq!(two.checked_add(1_u8), None);
        crate::assert_panics(move || two + 1_u8);
    }

    #[test]
    fn friend_override_coexists_with_same_type_default() {
        let six = EnumeratedEvenFacet::try_make(6).unwrap();
        let two = EnumeratedEvenFacet::try_make(2).unwrap();
        let mask = 3_u8;
        assert_eq!(six & mask, two);
        assert_eq!(six.checked_bitand(mask), Some(two));
        assert_eq!(six.checked_bitand(two), Some(two));
    }

    #[test]
    fn checked_only_proof_still_rejects_overflow() {
        let three = Triple::try_make(3).unwrap();
        let last = Triple::try_make(255).unwrap();
        assert_eq!(three.checked_add(three).map(Triple::raw), Some(6));
        assert_eq!(last.checked_add(three), None);
        assert_eq!(three.checked_add(1_u8), None);
    }

    #[test]
    fn checked_binary_forms_work_with_only_proof_overrides() {
        #[typekin::sequential(domain = -10..=10, with = external)]
        struct Small(i8);

        let five = Small::try_make(5).unwrap();
        let ten = Small::checked_add(five, five).unwrap();
        assert_eq!(ten.raw(), 10);
        assert_eq!(ten.checked_add(five), None);
    }
}

#[cfg(test)]
mod inherent {
    use crate::assert_no_method;
    use crate::fx_facet_ops::*;

    #[test]
    fn facet_checked_forms_are_not_inherent() {
        assert_no_method!(SeqPoint<Inbound>, checked_add);
        assert_no_method!(SeqPoint<Inbound>, checked_sub);
        assert_no_method!(SeqPoint<Inbound>, checked_mul);
        assert_no_method!(SeqPoint<Inbound>, checked_div);
        assert_no_method!(SeqPoint<Inbound>, checked_rem);
        assert_no_method!(SeqPoint<Inbound>, checked_shl);
        assert_no_method!(SeqPoint<Inbound>, checked_shr);
        assert_no_method!(SignedSeq, checked_neg);
        assert_no_method!(Triple, checked_add);
    }

    #[test]
    fn proven_unary_and_shift_forms_need_no_import() {
        let offset = Offset::try_make(-100).unwrap();
        assert_eq!(offset.checked_neg().map(Offset::raw), Some(100));
        let level = Level::try_make(1000).unwrap();
        assert_eq!(Level::checked_shr(level, 3).map(Level::raw), Some(125));
        assert_eq!(level.checked_shr(16), None);
    }

    #[test]
    fn saturating_under_checked_keeps_its_inherent_form() {
        #[typekin::integral(
            overlay = [saturating, checked],
            domain = ..=100,
            with = external,
        )]
        struct Fill(u8);

        let sixty = Fill::try_make(60).unwrap();
        assert_eq!((sixty + sixty).raw(), 100);
        assert_eq!(sixty.checked_add(sixty), None);
    }

    #[test]
    fn renamed_facet_prelude_supplies_checked_methods() {
        use crate::fx_facet::Nearby;
        use crate::fx_facet::kin::prelude::*;

        let one = Nearby::try_make(1).unwrap();
        assert_eq!(one.checked_add(2_u8).map(Nearby::raw), Some(3));
        assert_eq!(Nearby::checked_sub(one, one), None);
    }
}
