//! Per-type literal macros (`Port` → `port!`): constants checked at compile
//! time. Rejections are covered in `test_compile_fail_slow.rs`.

use typekin::prelude::*;

use crate::fx_lit::net::{
    Offset,
    Port,
    offset,
    port,
};
use crate::fx_lit::*;
use crate::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_builds_a_const_item() {
        let raw = HTTPS.raw();

        assert_eq!(raw, 443);
    }

    #[test]
    fn literal_builds_a_value_in_a_fn_body() {
        let port = port!(49_152);

        assert_eq!(port.raw(), 49_152);
    }

    #[test]
    fn literal_accepts_constant_expressions() {
        const SSH: u16 = 22;
        let named = port!(SSH);
        let max = port!(u16::MAX);

        assert_eq!(named.raw(), SSH);
        assert_eq!(max.raw(), u16::MAX);
    }

    #[test]
    fn literal_accepts_a_constant_named_value() {
        const VALUE: u16 = 443;
        let named = port!(VALUE);

        assert_eq!(named.raw(), VALUE);
    }

    #[test]
    fn literal_accepts_a_negative_signed_value() {
        let offset = offset!(-5);

        assert_eq!(offset.raw(), -5);
    }

    #[test]
    fn inline_form_builds_the_same_value() {
        let inline = port!(const 80);
        let item = port!(80);

        assert_eq!(inline.raw(), item.raw());
    }

    #[test]
    fn lit_path_needs_no_import_of_the_type() {
        let percent = net::percent!(100);

        assert_eq!(percent.raw(), 100);
    }

    #[test]
    fn generic_lit_path_takes_lifetime_and_const_arguments() {
        let spaced: placed::Spaced<'static, str, 3> =
            placed::spaced!(['static, str, 3]: 6);

        assert_eq!(spaced.raw(), 6);
    }

    #[test]
    fn float_literal_builds_a_float_backed_type() {
        let half = unit!(0.5);

        assert_eq!(half.raw(), 0.5);
    }

    #[test]
    fn circular_literal_builds_a_type_without_ordering() {
        let sequence = sequence!(u32::MAX);

        assert_eq!(sequence.raw(), u32::MAX);
    }

    #[test]
    fn bitflag_value_literal_builds_combined_bits() {
        let both = access_value!(0b11);

        assert!(both.contains(Access::Read));
        assert!(both.contains(Access::Write));
    }

    #[test]
    fn generic_literal_takes_explicit_arguments() {
        let tagged: Tagged<Out> = tagged!([Out]: 5);

        assert_eq!(tagged.raw(), 5);
    }

    #[test]
    fn generic_literal_takes_an_indexed_array_after_its_arguments() {
        let tagged: Tagged<Out> = tagged!([Out]: [5, 6, 7][1]);

        assert_eq!(tagged.raw(), 6);
    }

    #[test]
    fn generic_inline_literal_takes_an_indexed_array() {
        let tagged: Tagged<Out> = tagged!(const [5, 6, 7][0]);

        assert_eq!(tagged.raw(), 5);
    }

    #[test]
    fn generic_inline_literal_infers_arguments() {
        let tagged = inferred::<In>();

        assert_eq!(tagged.raw(), 3);
    }

    #[test]
    fn generic_inline_literal_takes_outer_parameters() {
        let tagged = explicit_inline::<Out>();

        assert_eq!(tagged.raw(), 4);
    }

    #[test]
    fn generic_literal_takes_lifetime_and_const_arguments() {
        let labeled: Labeled<'static, str, 3> = labeled!(['static, str, 3]: 6);

        assert_eq!(labeled.raw(), 6);
    }

    #[test]
    fn defaulted_generic_literal_takes_no_arguments() {
        let labeled: Labeled<'static> = labeled!(8);

        assert_eq!(labeled.raw(), 8);
    }

    #[test]
    fn defaulted_generic_literal_takes_an_indexed_array() {
        let labeled: Labeled<'static> = labeled!([7; 3][2]);

        assert_eq!(labeled.raw(), 7);
    }

    #[test]
    fn lit_name_overrides_the_derived_name() {
        let line = line_no!(12);

        assert_eq!(line.raw(), 12);
    }

    #[test]
    fn private_type_literal_is_path_addressable() {
        let grade = grade_by_path();

        assert_eq!(grade, 3);
    }

    #[test]
    fn same_named_public_types_get_separate_literals() {
        let net: Port = port!(80);
        let other = other_port();

        assert_eq!(net.raw(), 80);
        assert_eq!(other.raw(), 8080);
    }

    #[test]
    fn same_named_types_of_one_macro_get_separate_literals() {
        let primary = primary::listener!(80);
        let secondary = secondary::listener!(8080);

        assert_eq!(primary.raw(), 80);
        assert_eq!(secondary.raw(), 8080);
    }

    #[test]
    fn unvalidated_type_gets_the_macro_on_request() {
        let count = count!(7);

        assert_eq!(count.raw(), 7);
    }

    #[test]
    fn unvalidated_type_leaves_its_literal_name_free() {
        let plain = plain!();

        assert_eq!(plain, "caller's plain!");
    }

    #[test]
    fn without_lit_macro_leaves_the_literal_name_free() {
        let unlisted = unlisted!();

        assert_eq!(unlisted, "caller's unlisted!");
    }

    #[test]
    fn non_const_try_make_leaves_the_literal_name_free() {
        let runtime = runtime!();

        assert_eq!(runtime, "caller's runtime!");
    }
}

#[cfg(test)]
mod text {
    use typekin::prelude::*;

    use crate::fx_lit::chips::{
        ChipName,
        chip_name,
    };
    use crate::fx_lit::*;

    #[test]
    fn literal_builds_a_text_under_constraints() {
        let chip = chip_name!("smc");

        assert_eq!(chip.as_str(), "smc");
    }

    #[test]
    fn literal_builds_what_try_make_builds() {
        let text = "smc";
        let built = chip_name!("smc");
        let made = ChipName::try_from_str(text);
        assert!(made.is_ok(), "{text}");

        assert_eq!(built, made.unwrap());
    }

    #[test]
    fn literal_accepts_a_constant_expression() {
        const NAME: &str = "gpu";
        let chip = chip_name!(NAME);

        assert_eq!(chip.as_str(), NAME);
    }

    #[test]
    fn inline_form_builds_the_same_text() {
        let inline = chip_name!(const "abc");
        let item = chip_name!("abc");

        assert_eq!(inline, item);
    }

    #[test]
    fn literal_builds_a_member_of_the_domain() {
        let proto = chips::proto!("udp");

        assert_eq!(proto.as_str(), "udp");
    }

    #[test]
    fn explicit_literal_runs_a_const_callback() {
        let even = even_text!("ab");

        assert_eq!(even.as_str(), "ab");
    }

    #[test]
    fn explicit_literal_runs_a_const_reason_callback() {
        let word = word!("hello");

        assert_eq!(word.as_str(), "hello");
    }

    #[test]
    fn lit_name_overrides_the_text_literal_name() {
        let state = switch_state!("on");

        assert_eq!(state.as_str(), "on");
    }

    #[test]
    fn alloc_text_gets_the_literal() {
        let short = short!("abcd");

        assert_eq!(short.as_str(), "abcd");
    }

    #[test]
    fn unvalidated_text_gets_the_literal_on_request() {
        let note = note!("anything at all");

        assert_eq!(note.as_str(), "anything at all");
    }

    #[test]
    fn literal_check_validates_at_runtime() {
        let valid = ChipName::__TYPEKIN.literal("smc");
        let invalid = ChipName::__TYPEKIN.literal("SMC");

        assert!(valid.is_some());
        assert!(invalid.is_none());
    }

    #[test]
    fn callbacks_leave_the_literal_name_free() {
        let even_runtime = even_runtime!();

        assert_eq!(even_runtime, "caller's even_runtime!");
    }

    #[test]
    fn without_lit_macro_leaves_the_text_literal_name_free() {
        let unlisted = unlisted_text!();

        assert_eq!(unlisted, "caller's unlisted_text!");
    }

    #[test]
    fn konst_false_leaves_the_text_literal_name_free() {
        let runtime = runtime_text!();

        assert_eq!(runtime, "caller's runtime_text!");
    }

    #[test]
    fn unvalidated_text_leaves_its_literal_name_free() {
        let plain = plain_text!();

        assert_eq!(plain, "caller's plain_text!");
    }
}

#[cfg(all(test, not(feature = "nightly")))]
mod stable_text {
    use super::*;

    #[test]
    fn parsed_leaves_the_literal_name_free() {
        let parsed = parsed_text!();

        assert_eq!(parsed, "caller's parsed_text!");
    }
}
