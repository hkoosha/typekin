//! `lit!`: constants checked at compile time. Rejections are covered in
//! `test_compile_fail_slow.rs`.

use typekin::lit;
use typekin::prelude::*;

use crate::fx_lit::*;
use crate::*;

#[cfg(test)]
mod values {
    use super::*;

    #[test]
    fn literal_builds_a_const_item() {
        assert_eq!(HTTPS.raw(), 443);
    }

    #[test]
    fn literal_builds_a_value_in_a_fn_body() {
        let port = lit!(49_152 as Port);

        assert_eq!(port.raw(), 49_152);
    }

    #[test]
    fn literal_accepts_a_negative_literal() {
        let item = lit!(-5 as Offset);
        let inline = lit!(const -5 as Offset);

        assert_eq!(item.raw(), -5);
        assert_eq!(inline.raw(), -5);
    }

    #[test]
    fn literal_accepts_a_name() {
        const SSH: u16 = 22;
        let item = lit!(SSH as Port);
        let inline = lit!(const SSH as Port);

        assert_eq!(item.raw(), SSH);
        assert_eq!(inline.raw(), SSH);
    }

    #[test]
    fn literal_accepts_an_expression_in_parentheses() {
        const SSH: u16 = 22;
        let sum = lit!((SSH + 1) as Port);
        let path = lit!((u16::MAX) as Port);
        let inline = lit!(const (SSH + 1) as Port);

        assert_eq!(sum.raw(), 23);
        assert_eq!(path.raw(), u16::MAX);
        assert_eq!(inline.raw(), 23);
    }

    #[test]
    fn literal_needs_no_import_of_the_type() {
        let port = lit!(80 as crate::fx_lit::Port);

        assert_eq!(port.raw(), 80);
    }

    #[test]
    fn literal_runs_a_const_function_of_the_domain() {
        let even = lit!(4 as Even);

        assert_eq!(even.raw(), 4);
    }

    #[test]
    fn literal_builds_a_type_without_a_domain() {
        let count = lit!(0 as Count);
        let runtime = lit!(7 as RuntimeCount);

        assert_eq!(count.raw(), 0);
        assert_eq!(runtime.raw(), 7);
    }

    #[test]
    fn literal_builds_a_checked_type() {
        let level = lit!(100 as CheckedLevel);

        assert_eq!(level.raw(), 100);
    }

    #[test]
    fn literal_builds_a_float() {
        let half = lit!(0.5 as Unit);

        assert_eq!(half.raw(), 0.5);
    }

    #[test]
    fn literal_builds_a_bitflag_value() {
        let both = lit!(0b11 as AccessValue);

        assert!(both.contains(Access::Read));
        assert!(both.contains(Access::Write));
    }

    #[test]
    fn literal_builds_a_packed_record() {
        let header = lit!(0b1000_0101 as Header);

        assert_eq!(header.level().raw(), 5);
        assert!(header.urgent());
    }
}

#[cfg(test)]
mod generics {
    use super::*;

    #[test]
    fn literal_takes_explicit_arguments() {
        let tagged = lit!(5 as Tagged<Out>);

        assert_eq!(tagged.raw(), 5);
    }

    #[test]
    fn inline_literal_infers_arguments() {
        let tagged = inferred::<In>();

        assert_eq!(tagged.raw(), 3);
    }

    #[test]
    fn inline_literal_takes_outer_parameters() {
        let tagged = outer_parameter::<Out>();

        assert_eq!(tagged.raw(), 4);
    }

    #[test]
    fn literal_takes_lifetime_and_const_arguments() {
        let labeled = lit!(6 as Labeled<'static, str, 3>);
        let defaulted = lit!(8 as Labeled<'static>);

        assert_eq!(labeled.raw(), 6);
        assert_eq!(defaulted.raw(), 8);
    }
}

#[cfg(test)]
mod text {
    use super::*;

    #[test]
    fn literal_builds_a_text() {
        let item = lit!("smc" as ChipName);
        let inline = lit!(const "smc" as ChipName);

        assert_eq!(item.as_str(), "smc");
        assert_eq!(inline, item);
    }

    #[test]
    fn literal_accepts_a_name() {
        const NAME: &str = "gpu";
        let chip = lit!(NAME as ChipName);

        assert_eq!(chip.as_str(), NAME);
    }

    #[test]
    fn literal_builds_a_member_of_the_domain() {
        let proto = lit!("udp" as Proto);

        assert_eq!(proto.as_str(), "udp");
    }

    #[test]
    fn literal_runs_a_const_function_of_the_domain() {
        let even = lit!("ab" as EvenText);

        assert_eq!(even.as_str(), "ab");
    }

    #[test]
    fn literal_builds_a_text_without_a_domain() {
        let note = lit!("" as Note);

        assert_eq!(note.as_str(), "");
    }
}

/// Types that `lit!` can't build have no function for it.
#[cfg(test)]
mod absent {
    use super::*;

    #[test]
    fn konst_false_omits_the_function() {
        assert_no_associated_fn!(RuntimePort, __make_or_panic);
        assert_no_associated_fn!(RuntimeUnit, __make_or_panic);
        assert_no_associated_fn!(RuntimeText, __make_or_panic);
    }

    #[test]
    fn owned_texts_omit_the_function() {
        assert_no_associated_fn!(OwnedText, __make_or_panic);
        assert_no_associated_fn!(BoxText, __make_or_panic);
        assert_no_associated_fn!(ArcText, __make_or_panic);
    }

    #[test]
    fn user_written_bitflag_value_omits_the_function() {
        assert_no_associated_fn!(
            crate::fx_bitflag::DeclaredValue,
            __make_or_panic
        );
    }
}
