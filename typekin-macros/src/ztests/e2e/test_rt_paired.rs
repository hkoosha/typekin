use typekin::prelude::*;
use typekin::rt::Typekin;

use crate::fx_rt_paired::*;
use crate::*;

/// A domain-specialized operation: proven bodies agree with the runtime's
/// override on every operand pair.
#[cfg(test)]
mod proven {
    use super::*;

    #[test]
    fn bitand_agrees_on_every_pair() {
        for lhs in 0..=127u8 {
            for rhs in 0..=127u8 {
                let (inline_lhs, rt_lhs) = masks(lhs);
                let (inline_rhs, rt_rhs) = masks(rhs);

                let inline = (inline_lhs & inline_rhs).raw();
                let runtime = (rt_lhs & rt_rhs).raw();

                assert_eq!(inline, runtime, "{lhs} & {rhs}");
                assert_eq!(inline, lhs & rhs, "{lhs} & {rhs}");
            }
        }
    }

    #[test]
    fn checked_bitor_agrees_on_every_pair() {
        for lhs in 0..=127u8 {
            for rhs in 0..=127u8 {
                let (inline_lhs, rt_lhs) = masks(lhs);
                let (inline_rhs, rt_rhs) = masks(rhs);

                let inline =
                    inline_lhs.checked_bitor(inline_rhs).map(Mask::raw);
                let runtime = rt_lhs.checked_bitor(rt_rhs).map(RtMask::raw);

                assert_eq!(inline, runtime, "{lhs} | {rhs}");
                assert_eq!(inline, Some(lhs | rhs), "{lhs} | {rhs}");
            }
        }
    }
}

/// A reporting operator: the same `Ok`, the same rejected value, and the
/// same missing result.
#[cfg(test)]
mod reporting {
    use super::*;

    #[test]
    fn valid_sum_is_ok_on_both() {
        let ((inline_lhs, rt_lhs), (inline_rhs, rt_rhs)) =
            (scores(30), scores(40));

        let inline = (inline_lhs + inline_rhs).map(Score::raw);
        let runtime = (rt_lhs + rt_rhs).map(RtScore::raw);

        assert_eq!(inline, Ok(70));
        assert_eq!(runtime, inline);
    }

    #[test]
    fn invalid_sum_reports_the_value_on_both() {
        let ((inline_lhs, rt_lhs), (inline_rhs, rt_rhs)) =
            (scores(60), scores(70));

        let inline = (inline_lhs + inline_rhs).map(Score::raw);
        let runtime = (rt_lhs + rt_rhs).map(RtScore::raw);

        assert_eq!(inline, Err(Some(130)));
        assert_eq!(runtime, inline);
    }

    #[test]
    fn overflow_reports_no_result_on_both() {
        let (inline_lhs, rt_lhs) = scores(100);
        let factor = 3u8;

        let inline = (inline_lhs * factor).map(Score::raw);
        let runtime = (rt_lhs * factor).map(RtScore::raw);

        assert_eq!(inline, Err(None));
        assert_eq!(runtime, inline);
    }

    #[test]
    fn division_by_zero_reports_no_result_on_both() {
        let (inline_lhs, rt_lhs) = scores(50);
        let zero = 0u8;

        let inline = (inline_lhs / zero).map(Score::raw);
        let runtime = (rt_lhs / zero).map(RtScore::raw);

        assert_eq!(inline, Err(None));
        assert_eq!(runtime, inline);
    }
}

/// A friend operand converts through its seal on both backends.
#[cfg(test)]
mod friend {
    use super::*;

    #[test]
    fn friend_sum_agrees() {
        let bonus = Bonus::try_make(7).unwrap();
        let (inline, runtime) =
            (Total::try_make(90).unwrap(), RtTotal::try_make(90).unwrap());

        assert_eq!((inline + bonus).raw(), 97);
        assert_eq!((runtime + bonus).raw(), 97);
    }

    #[test]
    #[should_panic(expected = "Total: value not in ..=100")]
    fn invalid_friend_sum_panics_inline() {
        let bonus = Bonus::try_make(10).unwrap();

        let _ = Total::try_make(95).unwrap() + bonus;
    }

    #[test]
    #[should_panic(expected = "RtTotal: value not in ..=100")]
    fn invalid_friend_sum_panics_under_rt() {
        let bonus = Bonus::try_make(10).unwrap();

        let _ = RtTotal::try_make(95).unwrap() + bonus;
    }

    #[test]
    fn checked_friend_sum_agrees() {
        let bonus = Bonus::try_make(10).unwrap();
        let (inline, runtime) =
            (Total::try_make(95).unwrap(), RtTotal::try_make(95).unwrap());

        assert_eq!(inline.checked_add(bonus).map(Total::raw), None);
        assert_eq!(runtime.checked_add(bonus).map(RtTotal::raw), None);
    }
}

/// A raw output: the same primitive, and no assignment on either backend.
#[cfg(test)]
mod raw_output {
    use super::*;

    #[test]
    fn raw_sum_agrees() {
        let (inline, runtime) =
            (Raw::try_make(60).unwrap(), RtRaw::try_make(60).unwrap());

        let inline: u8 = inline + inline;
        let runtime: u8 = runtime + runtime;

        assert_eq!((inline, runtime), (120, 120));
    }

    #[test]
    fn no_assignment_on_either_backend() {
        assert_not_impl!(Raw: core::ops::AddAssign<Raw>);
        assert_not_impl!(Raw: core::ops::AddAssign<u8>);
        assert_not_impl!(RtRaw: core::ops::AddAssign<RtRaw>);
        assert_not_impl!(RtRaw: core::ops::AddAssign<u8>);
    }
}

/// The runtime's public construction and conversion paths, called by their
/// fully qualified trait names, agree with the inline type's inherent ones.
#[cfg(test)]
mod qualified {
    use super::*;

    #[test]
    fn try_construct_validates_as_try_make_does() {
        for raw in u8::MIN..=u8::MAX {
            let inline = Mask::try_make(raw).map(Mask::raw);
            let runtime =
                <RtMask as Typekin>::try_construct(raw).map(RtMask::raw);

            assert_eq!(inline, runtime, "{raw}");
        }
    }

    #[test]
    fn try_map_validates_the_mapped_value() {
        let (inline, runtime) = masks(100);

        let inline_ok = inline.try_map(|it| it + 27).map(Mask::raw);
        let runtime_ok =
            <RtMask as TryMap>::try_map(runtime, |it| it + 27).map(RtMask::raw);
        let inline_err = inline.try_map(|it| it + 28).map(Mask::raw);
        let runtime_err =
            <RtMask as TryMap>::try_map(runtime, |it| it + 28).map(RtMask::raw);

        assert_eq!((inline_ok, inline_err), (Ok(127), Err(128)));
        assert_eq!((runtime_ok, runtime_err), (inline_ok, inline_err));
    }

    #[test]
    fn try_into_prim_converts_as_the_inherent_method_does() {
        let (inline, runtime) = masks(100);

        let inline = inline.try_into_i8();
        let runtime = <RtMask as TryIntoPrim>::try_into_i8(runtime);

        assert_eq!(inline, Ok(100));
        assert_eq!(runtime, inline);
    }

    #[test]
    fn raw_reads_the_value_through_the_trait() {
        let (_, runtime) = masks(42);

        assert_eq!(<RtMask as Typekin>::raw(runtime), 42);
    }
}
