use typekin::prelude::*;

use crate::fx_bitflag::*;
use crate::*;

#[cfg(test)]
mod tests {
    use core::str::FromStr;

    use serde_test::{
        Compact,
        Configure,
        Readable,
        Token,
        assert_de_tokens_error,
        assert_tokens,
    };

    use super::*;
    use crate::{
        accepts_copy_clone,
        accepts_debug,
        accepts_hash,
        assert_not_impl,
        assert_panics,
        unsafe_assert_panics,
    };

    #[test]
    fn raw_identifier_enum_builds_its_value_type() {
        let one = r#Type::One;
        let two = r#Type::Two;
        let both: TypeValue = one.inserted(two);

        assert_eq!(both.raw(), 0b11);
    }

    #[test]
    fn raw_identifier_variant_is_named_without_its_prefix() {
        let read = Raw::Read;

        assert_eq!(read.name(), "Read");
        assert_eq!(RawValue::Read.to_string(), "Read");
    }

    #[test]
    fn raw_identifier_variant_parses_without_its_prefix() {
        let text = "Read";

        assert_eq!(Raw::from_name(text), Some(Raw::Read), "{text}");
        assert_eq!(Raw::from_str(text), Ok(Raw::Read), "{text}");
        assert_eq!(RawValue::from_str(text), Ok(RawValue::Read), "{text}");
    }

    #[test]
    fn value_empty() {
        let it = Thingy::empty();
        assert_eq!(it.raw(), 0b0);
    }

    #[test]
    fn value_named_constants_match_enum_variants() {
        assert_eq!(THINGY_READ_VALUE.raw(), Thingy::ReadThing.raw());
        assert_eq!(ThingyValue::FirstThing.raw(), Thingy::FirstThing.raw());
        assert_eq!(ThingyValue::WritersBlock.raw(), Thingy::WritersBlock.raw());
        assert_eq!(ThingyValue::Execute.raw(), Thingy::Execute.raw());
    }

    #[test]
    fn value_named_constants_match_as_patterns() {
        let read = ThingyValue::ReadThing;
        let raw = 0b001u8;

        assert!(matches!(read, ThingyValue::ReadThing));
        assert!(!matches!(read, ThingyValue::Execute));
        assert!(read == raw);
    }

    #[test]
    fn user_declared_value_type_compares() {
        let read = Declared::Read.into_value();
        let write = Declared::Write.into_value();

        assert!(read == Declared::Read.into_value());
        assert!(read != write);
        assert!(read < write);
    }

    #[test]
    fn enum_and_value_compare_both_ways() {
        let read = FullyGeneratedFlag::Read;
        let value = read.into_value();
        let write = FullyGeneratedFlag::Write.into_value();

        assert!(read == value);
        assert!(value == read);
        assert!(read != write);
        assert!(write != read);
    }

    #[test]
    fn full_bitflag_generates_common_enum_traits() {
        fn accepts_traits<
            T: Copy + Clone + core::fmt::Debug + Eq + Ord + core::hash::Hash,
        >() {
        }

        accepts_traits::<FullyGeneratedFlag>();
        assert_eq!(FULLY_GENERATED_FLAG_CLONE.raw(), 0b0001);
    }

    #[test]
    fn formats_debug_for_flags_and_values() {
        assert_eq!(format!("{:?}", FullyGeneratedFlag::Read), "Read");
        assert_eq!(
            format!("{:?}", FullyGeneratedFlag::Read.into_value()),
            "FullyGeneratedFlagValue(1)",
        );
    }

    #[test]
    fn generated_values_preserve_their_u8_layout() {
        fn assert_layout<T>() {
            assert_eq!(size_of::<T>(), size_of::<u8>());
            assert_eq!(align_of::<T>(), align_of::<u8>());
        }

        assert_layout::<ThingyValue>();
        assert_layout::<Thingy1Holder>();
        assert_layout::<Thingies2>();
    }

    #[test]
    fn from_bits_accepts_only_known_bits() {
        assert_eq!(
            ThingyValue::from_bits(0b011).map(ThingyValue::raw),
            Some(0b011)
        );
        assert_eq!(ThingyValue::from_bits(0b1011), None);
    }

    #[test]
    fn from_bits_retain_preserves_unknown_bits() {
        assert_eq!(ThingyValue::from_bits_retain(0b1011).raw(), 0b1011);
    }

    #[test]
    fn from_bits_truncate_discards_unknown_bits() {
        assert_eq!(ThingyValue::from_bits_truncate(0b1011).raw(), 0b011);
    }

    #[test]
    fn value_reports_known_and_unknown_bits() {
        let mixed = ThingyValue::from_bits_retain(0b1011);
        assert_eq!(mixed.known_bits(), 0b011);
        assert_eq!(mixed.unknown_bits(), 0b1000);
        assert!(mixed.contains_unknown_bits());
    }

    #[test]
    fn value_extracts_known_and_unknown_bits() {
        let mixed = ThingyValue::from_bits_retain(0b1011);
        assert_eq!(mixed.into_known_bits().raw(), 0b011);
        assert_eq!(mixed.into_unknown_bits().raw(), 0b1000);
    }

    #[test]
    fn known_bit_check_rejects_unknown_bits() {
        let mixed = ThingyValue::from_bits_retain(0b1011);
        assert_eq!(mixed.try_as_known_bits_only(), Err(mixed));
        assert_eq!(
            ThingyValue::from_bits_retain(0b011)
                .try_as_known_bits_only()
                .map(ThingyValue::raw),
            Ok(0b011)
        );
    }

    #[test]
    fn all_unknown_contains_only_unknown_bits() {
        let value = ThingyValue::all_unknown();
        assert_eq!(value.known_bits(), 0);
        assert!(value.contains_unknown_bits());
    }

    #[test]
    fn value_converts_to_a_flag_only_for_exact_named_bits() {
        assert_eq!(ThingyValue::ReadThing.into_flag(), Ok(Thingy::ReadThing));
        assert_eq!(
            ThingyValue::from_bits_retain(0b011).into_flag(),
            Err(ThingyValue::from_bits_retain(0b011))
        );
        assert_eq!(
            ThingyValue::from_bits_retain(0b1000).into_flag(),
            Err(ThingyValue::from_bits_retain(0b1000))
        );
    }

    #[test]
    fn all_flags_iterates_declared_flags() {
        assert_eq!(
            Thingy::iter().collect::<Vec<_>>(),
            [
                Thingy::FirstThing,
                Thingy::ReadThing,
                Thingy::WritersBlock,
                Thingy::Execute,
            ]
        );
    }

    #[test]
    fn all_values_iterates_the_values_of_all() {
        assert_eq!(
            Thingy::iter_values()
                .map(ThingyValue::raw)
                .collect::<Vec<_>>(),
            [
                1,
                2,
                4
            ]
        );
    }

    #[test]
    fn value_iter_known_flags_skips_zero_flags() {
        let mixed = ThingyValue::from_bits_retain(0b1011);
        assert_eq!(
            mixed.iter_known_flags().collect::<Vec<_>>(),
            [
                Thingy::ReadThing,
                Thingy::WritersBlock,
            ]
        );
    }

    #[test]
    fn value_iter_includes_unknown_bits() {
        let mixed = ThingyValue::from_bits_retain(0b1011);
        assert_eq!(
            mixed.iter().map(ThingyValue::raw).collect::<Vec<_>>(),
            [
                1,
                2,
                8
            ]
        );
    }

    #[test]
    fn value_iter_names_includes_present_known_flags() {
        let mixed = ThingyValue::from_bits_retain(0b1011);
        assert_eq!(
            mixed
                .iter_names()
                .map(|(name, value)| (name, value.raw()))
                .collect::<Vec<_>>(),
            [
                ("ReadThing", 1),
                ("WritersBlock", 2)
            ]
        );
    }

    #[test]
    fn defined_names_iterates_all_declared_flags() {
        assert_eq!(
            ThingyValue::iter_defined_names()
                .map(|(name, value)| (name, value.raw()))
                .collect::<Vec<_>>(),
            [
                ("FirstThing", 0),
                ("ReadThing", 1),
                ("WritersBlock", 2),
                ("Execute", 4),
            ]
        );
    }

    #[test]
    fn equal_names_iterates_matching_declarations() {
        assert_eq!(
            ThingyValue::FirstThing
                .iter_equal_names()
                .collect::<Vec<_>>(),
            ["FirstThing"]
        );
    }

    #[test]
    fn value_predicates_report_flag_membership() {
        let read = ThingyValue::ReadThing;
        let write = ThingyValue::WritersBlock;

        assert!(read.contains(Thingy::ReadThing));
        assert!(read.contains_all(read));
        assert!(!read.intersects(write));
    }

    #[test]
    fn value_non_mutating_set_operations_return_expected_bits() {
        let read = ThingyValue::ReadThing;
        let write = ThingyValue::WritersBlock;

        assert_eq!(read.inserted(write).raw(), 0b011);
        assert_eq!(read.removed(read).raw(), 0);
        assert_eq!(read.toggled(write).raw(), 0b011);
        assert_eq!(read.intersection(write).raw(), 0);
        assert_eq!(read.union(write).raw(), 0b011);
        assert_eq!(read.difference(write).raw(), 1);
        assert_eq!(read.symmetric_difference(write).raw(), 0b011);
        assert_eq!(read.complemented().raw(), 0b110);
        assert_eq!((!read).raw(), 0b110);
    }

    #[test]
    fn all_bits_predicates_distinguish_unknown_bits() {
        let unknown = ThingyValue::from_bits_retain(0b1000);
        assert!(ThingyValue::all().is_all());
        assert!(ThingyValue::all().is_exactly_all_known_bits());
        assert!(ThingyValue::all().inserted(unknown).is_all());
        assert!(
            !ThingyValue::all()
                .inserted(unknown)
                .is_exactly_all_known_bits()
        );
    }

    #[test]
    fn value_mutating_set_operations_update_bits() {
        let read = ThingyValue::ReadThing;
        let write = ThingyValue::WritersBlock;
        let execute = ThingyValue::Execute;
        let mut value = read;
        value.insert(write);
        assert_eq!(value.raw(), 0b011);
        value.remove(read);
        assert_eq!(value.raw(), 0b010);
        value.toggle(execute);
        assert_eq!(value.raw(), 0b110);
        value.set(write, false);
        assert_eq!(value.raw(), 0b100);
        value.set(read, true);
        assert_eq!(value.raw(), 0b101);
        value.remove(read);
        assert_eq!(value.raw(), 0b100);
        value.complement();
        assert_eq!(value.raw(), 0b011);
        value.clear();
        assert!(value.is_empty());
    }

    #[test]
    fn value_truncation_removes_unknown_bits() {
        let read = ThingyValue::ReadThing;
        let unknown = ThingyValue::from_bits_retain(0b1000);
        let mut mixed = read.inserted(unknown);
        mixed.truncate();
        assert_eq!(mixed.raw(), 1);
        assert_eq!(read.inserted(unknown).truncated().raw(), 1);
    }

    #[test]
    fn display_formats_enum_variant_names() {
        assert_eq!(format!("{}", Thingy::FirstThing), "FirstThing");
        assert_eq!(format!("{}", Thingy::Execute), "Execute");
        assert_eq!(format!("{:.4}", Thingy::Execute), "Exec");
        assert_eq!(format!("{:>10.4}", Thingy::Execute), "      Exec");
        assert_eq!(format!("{:*^11}", Thingy::Execute), "**Execute**");
        assert_eq!(format!("{:+05}", Thingy::Execute), "Execute");
    }

    #[test]
    fn display_formats_combined_and_unknown_value_bits() {
        let combined = Thingy::ReadThing | Thingy::WritersBlock;
        assert_eq!(format!("{}", combined), "ReadThing | WritersBlock");
        assert_eq!(format!("{:05}", combined), "ReadThing | WritersBlock");
        assert_eq!(format!("{}", Thingy::from_bits_retain(0b1000)), "0x8");
        assert_eq!(
            format!("{}", Thingy::from_bits_retain(0b1011)),
            "ReadThing | WritersBlock | 0x8"
        );
    }

    #[test]
    fn value_text_parses_empty_known_composite_and_unknown_bits() {
        assert_eq!(ThingyValue::empty().to_string(), "");
        assert_eq!(ThingyValue::from_str(""), Ok(ThingyValue::empty()));

        assert_eq!(ThingyValue::ReadThing.to_string(), "ReadThing");
        assert_eq!(
            ThingyValue::from_str("ReadThing"),
            Ok(ThingyValue::ReadThing),
        );
        assert_eq!(Thingy::from_str("ReadThing"), Ok(Thingy::ReadThing));

        let combined = ThingyValue::ReadThing | ThingyValue::WritersBlock;
        assert_eq!(combined.to_string(), "ReadThing | WritersBlock");
        assert_eq!(
            ThingyValue::from_str("ReadThing | WritersBlock"),
            Ok(combined),
        );

        let unknown = ThingyValue::from_bits_retain(0b1000);
        assert_eq!(unknown.to_string(), "0x8");
        assert_eq!(ThingyValue::from_str("0x8"), Ok(unknown));
        assert_eq!(
            ThingyValue::from_str("ReadThing | 0x8"),
            Ok(ThingyValue::ReadThing | unknown),
        );

        let composite = CompositeFlagValue::from_str("ReadWrite").unwrap();
        assert_eq!(composite.raw(), 0b0011);
        assert_eq!(composite.to_string(), "Read | Write");
    }

    #[test]
    fn value_text_rejects_malformed_unknown_overflow_and_invalid_values() {
        assert_eq!(ThingyValue::from_str("ReadThing || WritersBlock"), Err(()));
        assert_eq!(ThingyValue::from_str("Unknown"), Err(()));
        assert_eq!(ThingyValue::from_str("0x"), Err(()));
        assert_eq!(ThingyValue::from_str("0x+8"), Err(()));
        assert_eq!(ThingyValue::from_str("0x-8"), Err(()));
        assert_eq!(ThingyValue::from_str("0x100"), Err(()));
        assert_eq!(Thingy1Holder::from_str("0x8"), Err(()));
    }

    #[test]
    fn text_with_outer_spaces_is_rejected() {
        let text = " ReadThing ";
        assert_eq!(Thingy::from_str(text), Err(()), "{text:?}");
        assert_eq!(ThingyValue::from_str(text), Err(()), "{text:?}");
    }

    #[test]
    fn inline_text_with_outer_spaces_is_rejected() {
        let text = " Read ";
        assert_eq!(InlineTextFlag::from_str(text), Err(()), "{text:?}");
        assert_eq!(InlineTextFlagValue::from_str(text), Err(()), "{text:?}");
    }

    #[test]
    fn text_with_other_spaces_around_the_separator_is_rejected() {
        let (narrow, wide) = ("ReadThing|WritersBlock", "ReadThing  | 0x8");
        assert_eq!(ThingyValue::from_str(narrow), Err(()), "{narrow:?}");
        assert_eq!(ThingyValue::from_str(wide), Err(()), "{wide:?}");
    }

    #[test]
    fn text_of_spaces_is_not_the_empty_set() {
        let text = " ";
        assert_eq!(ThingyValue::from_str(text), Err(()), "{text:?}");
    }

    #[test]
    fn inline_text_reads_what_display_writes() {
        let value = InlineTextFlagValue::from_bits_retain(0b1011);
        let text = value.to_string();
        assert_eq!(text, "Read | Write | 0x8");
        assert_eq!(InlineTextFlagValue::from_str(&text), Ok(value));
    }

    #[test]
    fn value_text_round_trips_known_unknown_and_all_bits() {
        fn assert_round_trip(bits: u8) {
            let value = ThingyValue::from_bits_retain(bits);
            assert_eq!(
                ThingyValue::from_str(&value.to_string()),
                Ok(value),
                "{bits:#x}",
            );
        }

        assert_round_trip(0);
        assert_round_trip(0b0001);
        assert_round_trip(0b0010);
        assert_round_trip(0b0100);
        assert_round_trip(0b1000);
        assert_round_trip(0b1_0000);
        assert_round_trip(0b10_0000);
        assert_round_trip(0b100_0000);
        assert_round_trip(u8::MAX);
    }

    #[test]
    fn bitflag_serde_auto_uses_text_for_readable_and_bits_for_compact_formats()
    {
        let value = AutoSerdeFlagValue::from_bits_retain(0b1011);
        assert_tokens(&value.readable(), &[Token::Str("Read | Write | 0x8")]);
        assert_tokens(&value.compact(), &[Token::U8(0b1011)]);
        assert_tokens(&AutoSerdeFlag::Read.readable(), &[Token::Str("Read")]);
        assert_tokens(&AutoSerdeFlag::Read.compact(), &[Token::U8(1)]);
        assert_de_tokens_error::<Compact<AutoSerdeFlag>>(
            &[Token::U8(3)],
            "AutoSerdeFlag: unknown flag value: 3",
        );
    }

    #[test]
    fn bitflag_serde_rejects_an_unknown_name_for_the_enum() {
        assert_de_tokens_error::<Readable<AutoSerdeFlag>>(
            &[Token::Str("Nope")],
            "AutoSerdeFlag: unknown flag name: Nope",
        );
    }

    #[test]
    fn bitflag_serde_rejects_text_that_is_no_names_and_bits() {
        assert_de_tokens_error::<Readable<AutoSerdeFlagValue>>(
            &[Token::Str("Read | Nope")],
            "AutoSerdeFlagValue: text not AutoSerdeFlag names and hex bits: \
            Read | Nope",
        );
    }

    #[test]
    fn bitflag_serde_rejects_outer_spaces() {
        assert_de_tokens_error::<Readable<AutoSerdeFlag>>(
            &[Token::Str(" Read ")],
            "AutoSerdeFlag: unknown flag name:  Read ",
        );
        assert_de_tokens_error::<Readable<AutoSerdeFlagValue>>(
            &[Token::Str(" Read ")],
            "AutoSerdeFlagValue: text not AutoSerdeFlag names and hex bits:  \
            Read ",
        );
    }

    #[test]
    fn inline_bitflag_serde_rejects_outer_spaces() {
        assert_de_tokens_error::<Readable<InlineTextFlagValue>>(
            &[Token::Str(" Read ")],
            "InlineTextFlagValue: text not InlineTextFlag names and hex \
            bits:  Read ",
        );
    }

    #[test]
    fn bitflag_serde_name_and_value_modes_are_forced() {
        let named = NameSerdeFlag::Read | NameSerdeFlag::Write;
        assert_tokens(&named.readable(), &[Token::Str("Read | Write")]);
        assert_tokens(&named.compact(), &[Token::Str("Read | Write")]);

        let valued = ValueSerdeFlag::Read | ValueSerdeFlag::Write;
        assert_tokens(&valued.readable(), &[Token::U8(3)]);
        assert_tokens(&valued.compact(), &[Token::U8(3)]);
    }

    #[test]
    fn bitflag_serde_retains_unknown_bits_and_revalidates_values() {
        let unknown = AutoSerdeFlagValue::from_bits_retain(0b1000);
        assert_tokens(&unknown.compact(), &[Token::U8(0b1000)]);
        assert_de_tokens_error::<Compact<ValidatedSerdeFlagValue>>(
            &[Token::U8(0b1000)],
            "ValidatedSerdeFlagValue: value not in 0..=7: 8",
        );
        assert_de_tokens_error::<Readable<ValidatedSerdeFlagValue>>(
            &[Token::Str("0x8")],
            "ValidatedSerdeFlagValue: value not in 0..=7: 0x8",
        );
    }

    #[test]
    fn value_from_owned_integral_friend() {
        let raw = 0b011u8;
        let it = ThingyValue::of(raw);
        assert_eq!(it.raw(), raw);
    }

    #[test]
    fn enum_left_bitwise_owned_generated_value_friend() {
        let rhs = Thingy::WritersBlock.into_value();
        let it = Thingy::ReadThing | rhs;
        assert_eq!(it.raw(), 0b011);
    }

    #[test]
    fn enum_left_bitwise_owned_configured_friend() {
        let rhs = 0b010u8;
        let it = Thingy::ReadThing | rhs;
        assert_eq!(it.raw(), 0b011);
    }

    #[test]
    fn value_left_bitwise_owned_generated_enum_friend() {
        let value = Thingy::ReadThing.into_value();
        let it = value | Thingy::WritersBlock;
        assert_eq!(it.raw(), 0b011);
    }

    #[test]
    fn value_bitxor_assignment_is_generated_by_default() {
        let rhs = ThingyValue::WritersBlock;
        let mut value = ThingyValue::from_bits_retain(0b011);
        value ^= rhs;

        assert_eq!(value.raw(), 0b001);
    }

    #[test]
    fn nested_without_assign_removes_value_assignments() {
        let read = UnassignedFlagValue::Read;
        let write = UnassignedFlagValue::Write;
        let combined = read ^ write;

        assert_eq!(combined.raw(), 0b11);
        assert_not_impl!(
            UnassignedFlagValue: core::ops::BitXorAssign<UnassignedFlagValue>
        );
        assert_not_impl!(
            UnassignedFlagValue: core::ops::BitOrAssign<UnassignedFlagValue>
        );
    }

    #[test]
    fn nested_integral_ranges_reject_invalid_bits() {
        assert_panics(|| Thingy1::from_bits_retain(0b1000));
    }

    #[test]
    fn value_name() {
        let _ = Thingies2::all();
        assert_eq!(Thingies2::ReadThing.raw(), Thingy2::ReadThing.raw());
    }

    #[test]
    fn bitflag_value_apis_are_const_usable() {
        assert_eq!(RETAINED.raw(), 0b1011);
        assert_eq!(RETAINED.known_bits(), 0b011);
        assert_eq!(RETAINED.unknown_bits(), 0b1000);
        assert_eq!(TRUNCATED.raw(), 0b011);
        assert_eq!(SET_ALGEBRA.raw(), 0b111);
        assert_eq!(FROM_ENUM.raw(), 0b001);
    }

    #[test]
    fn generated_value_preserves_the_u8_layout_const() {
        assert_eq!(size_of::<ConstFlagValue>(), size_of::<u8>());
        assert_eq!(align_of::<ConstFlagValue>(), align_of::<u8>());
    }

    #[test]
    fn root_display_overrides_nested_disable_in_either_order() {
        assert_eq!(format!("{}", RootBeforeNested::Read), "Read");
        assert_eq!(
            format!("{}", RootBeforeNested::Read | RootBeforeNested::Write),
            "Read | Write"
        );
        assert_eq!(format!("{}", NestedBeforeRoot::Write), "Write");
        assert_eq!(
            format!("{}", NestedBeforeRoot::Read | NestedBeforeRoot::Write),
            "Read | Write"
        );
    }

    #[test]
    fn nested_display_formats_values_without_root_opt_in() {
        assert_eq!(
            format!("{}", NestedOnly::Read | NestedOnly::Write),
            "Read | Write"
        );
        assert_eq!(
            format!("{:+05}", NestedOnly::from_bits_retain(0b1000)),
            "0x8"
        );
    }

    #[test]
    fn disabling_root_preserves_nested_value_opt_in_in_either_order() {
        assert_eq!(
            format!(
                "{}",
                DisabledRootBeforeNested::Read
                    | DisabledRootBeforeNested::Write
            ),
            "Read | Write"
        );
        assert_eq!(
            format!(
                "{}",
                NestedBeforeDisabledRoot::Read
                    | NestedBeforeDisabledRoot::Write
            ),
            "Read | Write"
        );
        assert_eq!(
            format!(
                "{:04}",
                DisabledRootBeforeNested::from_bits_retain(0b1000)
            ),
            "0x8"
        );
        assert_eq!(
            format!(
                "{:04}",
                NestedBeforeDisabledRoot::from_bits_retain(0b1000)
            ),
            "0x8"
        );
    }

    #[test]
    fn generated_values_preserve_their_u8_layout_on_disabled_ordered() {
        fn assert_layout<T>() {
            assert_eq!(size_of::<T>(), size_of::<u8>());
            assert_eq!(align_of::<T>(), align_of::<u8>());
        }

        assert_layout::<RootBeforeNestedValue>();
        assert_layout::<NestedBeforeRootValue>();
        assert_layout::<NestedOnlyValue>();
        assert_layout::<DisabledRootBeforeNestedValue>();
        assert_layout::<NestedBeforeDisabledRootValue>();
    }

    #[test]
    fn unsigned_display_uses_retain_text() {
        assert_eq!(DisplayWide::from_bits_retain(0).to_string(), "");
        assert_eq!(
            DisplayWide::from_bits_retain(0x8000_0001).to_string(),
            "Low | High",
        );
        assert_eq!(
            DisplayWide::from_bits_retain(u32::MAX).to_string(),
            "Low | High | 0x7ffffffe",
        );
    }

    #[test]
    fn display_ignores_numeric_formatter_options() {
        let value = DisplayWide::from_bits_retain(u32::MAX);
        assert_eq!(format!("{value:+014}"), "Low | High | 0x7ffffffe");
        assert_eq!(format!("{value:*^15.2}"), "Low | High | 0x7ffffffe");
    }

    #[test]
    fn signed_display_uses_unsigned_hex_for_remaining_bits() {
        assert_eq!(DisplaySigned::from_bits_retain(0).to_string(), "");
        assert_eq!(
            DisplaySigned::from_bits_retain(i16::MIN).to_string(),
            "0x8000",
        );
        assert_eq!(
            DisplaySigned::from_bits_retain(-123).to_string(),
            "Positive | 0xff84",
        );
        assert_eq!(
            DisplaySigned::from_bits_retain(i16::MAX).to_string(),
            "Positive | 0x7ffe",
        );
        assert_eq!(
            DisplaySigned::from_bits_retain(-1).to_string(),
            "Positive | Negative",
        );
    }

    #[test]
    fn signed_text_round_trips() {
        for raw in [
            i16::MIN,
            -123,
            -1,
            0,
            i16::MAX,
        ] {
            let value = DisplaySigned::from_bits_retain(raw);
            let parsed = DisplaySignedValue::from_str(&value.to_string());

            assert_eq!(parsed.map(DisplaySignedValue::bits), Ok(raw), "{raw}");
        }
    }

    #[test]
    fn generated_values_preserve_their_declared_integer_layout() {
        assert_eq!(size_of::<DisplayWideValue>(), size_of::<u32>());
        assert_eq!(align_of::<DisplayWideValue>(), align_of::<u32>());
        assert_eq!(size_of::<DisplaySignedValue>(), size_of::<i16>());
        assert_eq!(align_of::<DisplaySignedValue>(), align_of::<i16>());
    }

    #[test]
    fn untrusted_generated_value_friend_rejects_invalid_value() {
        let raw = 3;
        assert_panics(|| FlagsValue::of(DefaultBits(raw)));
        assert_panics(|| FlagsValue::of(CheckedBits(raw)));

        assert_eq!(FlagsValue::of(DefaultBits(6)).raw(), 6);
        assert_eq!(FlagsValue::of(CheckedBits(6)).raw(), 6);
    }

    #[test]
    fn untrusted_generated_value_friend_rejects_unknown_bits() {
        let raw = 8;
        assert_panics(|| FlagsValue::of(DefaultBits(raw)));
        assert_panics(|| FlagsValue::of(CheckedBits(raw)));

        assert_eq!(FlagsValue::of(DefaultBits(6)).raw(), 6);
        assert_eq!(FlagsValue::of(CheckedBits(6)).raw(), 6);
    }

    #[test]
    fn generated_value_friend_try_of_reports_the_rejected_raw_value() {
        let raw = 3;

        let value = FlagsValue::try_of(DefaultBits(raw));

        assert_eq!(value.unwrap_err(), raw, "{raw}");
    }

    #[test]
    fn generated_value_friend_try_of_accepts_a_valid_value() {
        let raw = 6;

        let value = FlagsValue::try_of(DefaultBits(raw));

        assert_eq!(value.map(FlagsValue::raw), Ok(raw), "{raw}");
    }

    #[test]
    fn bit_friend_combines_with_the_enum_and_its_value() {
        assert_eq!((Flags::Read | BitOnlyBits(4)).raw(), 6);
        assert_eq!((Flags::Read.into_value() | BitOnlyBits(4)).raw(), 6);
    }

    #[test]
    fn bit_friend_of_the_enum_validates_the_result() {
        for rhs in [
            1,
            8,
        ] {
            let result = std::panic::catch_unwind(|| {
                return Flags::Read | BitOnlyBits(rhs);
            });

            assert!(result.is_err(), "{rhs}");
        }
    }

    #[test]
    fn bit_friend_of_the_value_validates_the_result() {
        for rhs in [
            1,
            8,
        ] {
            let result = std::panic::catch_unwind(|| {
                return Flags::Read.into_value() | BitOnlyBits(rhs);
            });

            assert!(result.is_err(), "{rhs}");
        }
    }

    #[test]
    fn rejected_bit_friend_assignment_keeps_the_value() {
        for rhs in [
            1,
            8,
        ] {
            let mut flags = Flags::Read.into_value();
            let result =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    flags |= BitOnlyBits(rhs)
                }));

            assert!(result.is_err(), "{rhs}");
            assert_eq!(flags.raw(), 2, "{rhs}");
        }
    }

    #[test]
    fn value_try_make_rejects_invalid_and_unknown_bits() {
        for raw in [
            3,
            8,
        ] {
            assert_eq!(FlagsValue::try_make(raw), Err(raw), "{raw}");
        }
    }

    #[test]
    fn generated_value_preserves_the_u8_layout() {
        assert_eq!(size_of::<FlagsValue>(), size_of::<u8>());
        assert_eq!(align_of::<FlagsValue>(), align_of::<u8>());
    }

    #[test]
    fn lens_multiple_domain_admitting_zero_is_accepted() {
        let zero = 0;
        let multiple = 2;
        let zero_result =
            OffThreeFlagValue::try_make(zero).map(OffThreeFlagValue::raw);

        assert_eq!(zero_result, Ok(zero), "{zero}");
        assert_eq!(OffThreeFlagValue::try_make(multiple), Err(multiple));
    }

    #[test]
    fn default_konst_makes_value_api_const() {
        assert_eq!(DEFAULT_RETAINED.raw(), 0b1011);
        assert_eq!(DEFAULT_UNION.raw(), 0b101);
    }

    #[test]
    fn explicit_derive_flags_generate_enum_traits() {
        accepts_copy_clone::<DerivedFlag>();
        accepts_hash::<DerivedFlag>();
        accepts_debug::<DerivedFlag>();
    }

    #[test]
    fn disabled_derive_flags_omit_hash_and_debug() {
        accepts_copy_clone::<UnderivedFlag>();
        assert_not_impl!(UnderivedFlag: core::hash::Hash);
        assert_not_impl!(UnderivedFlag: core::fmt::Debug);
    }

    #[test]
    fn without_display_omits_enum_and_value_display() {
        assert_not_impl!(UndisplayedFlag: core::fmt::Display);
        assert_not_impl!(UndisplayedFlagValue: core::fmt::Display);
    }

    #[test]
    fn nested_without_display_omits_value_display() {
        assert_not_impl!(UndisplayedValueFlag: core::fmt::Display);
        assert_not_impl!(UndisplayedValueFlagValue: core::fmt::Display);
    }

    #[test]
    fn nested_unit_error_keeps_constructor_errors() {
        let raw = 0b1000;
        let text = "0x8";
        let made = UnitErrorFlagValue::try_make(raw);
        let parsed = UnitErrorFlagValue::from_str(text);

        assert_eq!(made, Err(raw), "{raw:#x}");
        assert_eq!(parsed, Err(()), "{text}");
    }

    #[test]
    fn signed_value_lacks_neg_without_nested_integral() {
        assert_not_impl!(SignedWithoutNestedValue: core::ops::Neg);
    }

    #[test]
    fn signed_value_lacks_neg_with_empty_nested_integral() {
        assert_not_impl!(SignedEmptyNestedValue: core::ops::Neg);
    }

    #[test]
    fn unsigned_value_lacks_neg_without_nested_integral() {
        assert_not_impl!(UnsignedWithoutNestedValue: core::ops::Neg);
    }

    #[test]
    fn unsigned_value_lacks_neg_with_empty_nested_integral() {
        assert_not_impl!(UnsignedEmptyNestedValue: core::ops::Neg);
    }

    #[test]
    fn value_lacks_arithmetic_and_float_conversions_but_shifts() {
        // `Thingy`'s value type has the friend `Math for u8`.
        assert_not_impl!(ThingyValue: core::ops::Add<ThingyValue>);
        assert_not_impl!(ThingyValue: core::ops::Add<u8>);
        assert_not_impl!(ThingyValue: core::ops::Sub<u8>);
        assert_not_impl!(ThingyValue: core::ops::Mul<u8>);
        assert_not_impl!(ThingyValue: core::ops::Div<u8>);
        assert_not_impl!(ThingyValue: core::ops::Rem<u8>);
        assert_not_impl!(ThingyValue: core::ops::AddAssign<u8>);
        assert_not_impl!(ThingyValue: core::convert::Into<f64>);
        assert_not_impl!(ThingyValue: core::convert::TryInto<f32>);
        assert_no_method!(ThingyValue, into_f64);
        assert_no_method!(ThingyValue, try_into_f32);

        let read = ThingyValue::ReadThing;
        assert_eq!((read << 1u32).raw(), 0b010);
    }

    #[test]
    fn empty_friend_lists_keep_only_the_automatic_value_friend() {
        let rhs = 0b10u8;
        let combined = FriendlessFlagValue::Read | rhs;

        assert_eq!(combined.raw(), 0b11, "{rhs:#b}");
        assert_not_impl!(FriendlessFlag: core::ops::BitOr<u8>);
    }

    #[test]
    fn nested_math_and_bit_friend_operates_on_values() {
        let read = MathBitFlagValue::Read;
        let rhs = 4;
        let made = MathBitFlagValue::of(MathBitBits(rhs));

        assert_eq!((read | MathBitBits(rhs)).raw(), 6, "{rhs}");
        assert_eq!(made.raw(), rhs, "{rhs}");
    }

    #[test]
    fn nested_math_and_bit_friend_rejects_invalid_results() {
        let read = MathBitFlagValue::Read;
        let odd = 1;

        assert_panics(|| read | MathBitBits(odd));
        assert_panics(|| MathBitFlagValue::of(MathBitBits(odd)));
    }
}

#[cfg(test)]
#[cfg(target_pointer_width = "64")]
mod pointer_width_64 {
    use super::*;

    #[test]
    fn pointer_bitflag_value_exposes_upper_bytes_on_64_bit_targets() {
        let value = PointerFlagValue::of(0x0123_4567_89ab_cdefu64);
        let upper_byte = value.byte4();
        let highest_byte = value.byte7();
        let raw: u64 = value.into();

        assert_eq!(upper_byte, 0x67);
        assert_eq!(highest_byte, 0x01);
        assert_eq!(raw, 0x0123_4567_89ab_cdef);
    }

    #[test]
    fn pointer_bitflag_value_checks_u32_narrowing_on_64_bit_targets() {
        let value = PointerFlagValue::of(1u64 << 32);
        let result = value.try_into_u32();
        let via_trait: Result<u32, ()> = value.try_into();

        assert_eq!(result, Err(()));
        assert_eq!(via_trait, Err(()));
    }
}

#[cfg(test)]
mod display_native_values {
    use super::*;

    #[test]
    fn displays_zero_wide_value_with_signed_minimum() {
        assert_eq!(Wide::High.to_string(), "High");
        assert_eq!(Signed::Negative.to_string(), "Negative");

        let raw = 0u32;
        let value = Wide::from_bits_retain(raw);
        assert_display(value, "");

        let raw = i16::MIN;
        let value = Signed::from_bits_retain(raw);
        assert_display(value, "0x8000");
    }

    #[test]
    fn displays_zero_wide_value_with_positive_signed_value() {
        assert_eq!(Wide::High.to_string(), "High");
        assert_eq!(Signed::Negative.to_string(), "Negative");

        let raw = 0u32;
        let value = Wide::from_bits_retain(raw);
        assert_display(value, "");

        let raw = -123;
        let value = Signed::from_bits_retain(raw);
        assert_display(value, "Positive | 0xff84");
    }

    #[test]
    fn displays_zero_wide_value_with_zero_signed_value() {
        assert_eq!(Wide::High.to_string(), "High");
        assert_eq!(Signed::Negative.to_string(), "Negative");

        let raw = 0u32;
        let value = Wide::from_bits_retain(raw);
        assert_display(value, "");

        let raw = 0;
        let value = Signed::from_bits_retain(raw);
        assert_display(value, "");
    }

    #[test]
    fn displays_zero_wide_value_with_signed_maximum() {
        assert_eq!(Wide::High.to_string(), "High");
        assert_eq!(Signed::Negative.to_string(), "Negative");

        let raw = 0u32;
        let value = Wide::from_bits_retain(raw);
        assert_display(value, "");

        let raw = i16::MAX;
        let value = Signed::from_bits_retain(raw);
        assert_display(value, "Positive | 0x7ffe");
    }

    #[test]
    fn displays_wide_high_bit_value_with_signed_minimum() {
        assert_eq!(Wide::High.to_string(), "High");
        assert_eq!(Signed::Negative.to_string(), "Negative");

        let raw = 0x8000_0001;
        let value = Wide::from_bits_retain(raw);
        assert_display(value, "Low | High");

        let raw = i16::MIN;
        let value = Signed::from_bits_retain(raw);
        assert_display(value, "0x8000");
    }

    #[test]
    fn displays_wide_high_bit_value_with_positive_signed_value() {
        assert_eq!(Wide::High.to_string(), "High");
        assert_eq!(Signed::Negative.to_string(), "Negative");

        let raw = 0x8000_0001;
        let value = Wide::from_bits_retain(raw);
        assert_display(value, "Low | High");

        let raw = -123;
        let value = Signed::from_bits_retain(raw);
        assert_display(value, "Positive | 0xff84");
    }

    #[test]
    fn displays_wide_high_bit_value_with_zero_signed_value() {
        assert_eq!(Wide::High.to_string(), "High");
        assert_eq!(Signed::Negative.to_string(), "Negative");

        let raw = 0x8000_0001;
        let value = Wide::from_bits_retain(raw);
        assert_display(value, "Low | High");

        let raw = 0;
        let value = Signed::from_bits_retain(raw);
        assert_display(value, "");
    }

    #[test]
    fn displays_wide_high_bit_value_with_signed_maximum() {
        assert_eq!(Wide::High.to_string(), "High");
        assert_eq!(Signed::Negative.to_string(), "Negative");

        let raw = 0x8000_0001;
        let value = Wide::from_bits_retain(raw);
        assert_display(value, "Low | High");

        let raw = i16::MAX;
        let value = Signed::from_bits_retain(raw);
        assert_display(value, "Positive | 0x7ffe");
    }

    #[test]
    fn displays_wide_maximum_value_with_signed_minimum() {
        assert_eq!(Wide::High.to_string(), "High");
        assert_eq!(Signed::Negative.to_string(), "Negative");

        let raw = u32::MAX;
        let value = Wide::from_bits_retain(raw);
        assert_display(value, "Low | High | 0x7ffffffe");

        let raw = i16::MIN;
        let value = Signed::from_bits_retain(raw);
        assert_display(value, "0x8000");
    }

    #[test]
    fn displays_wide_maximum_value_with_positive_signed_value() {
        assert_eq!(Wide::High.to_string(), "High");
        assert_eq!(Signed::Negative.to_string(), "Negative");

        let raw = u32::MAX;
        let value = Wide::from_bits_retain(raw);
        assert_display(value, "Low | High | 0x7ffffffe");

        let raw = -123;
        let value = Signed::from_bits_retain(raw);
        assert_display(value, "Positive | 0xff84");
    }

    #[test]
    fn displays_wide_maximum_value_with_zero_signed_value() {
        assert_eq!(Wide::High.to_string(), "High");
        assert_eq!(Signed::Negative.to_string(), "Negative");

        let raw = u32::MAX;
        let value = Wide::from_bits_retain(raw);
        assert_display(value, "Low | High | 0x7ffffffe");

        let raw = 0;
        let value = Signed::from_bits_retain(raw);
        assert_display(value, "");
    }

    #[test]
    fn displays_wide_maximum_value_with_signed_maximum() {
        assert_eq!(Wide::High.to_string(), "High");
        assert_eq!(Signed::Negative.to_string(), "Negative");

        let raw = u32::MAX;
        let value = Wide::from_bits_retain(raw);
        assert_display(value, "Low | High | 0x7ffffffe");

        let raw = i16::MAX;
        let value = Signed::from_bits_retain(raw);
        assert_display(value, "Positive | 0x7ffe");
    }

    #[test]
    fn generated_values_preserve_their_declared_integer_layout() {
        assert_eq!(size_of::<WideValue>(), size_of::<u32>());
        assert_eq!(align_of::<WideValue>(), align_of::<u32>());
        assert_eq!(size_of::<SignedValue>(), size_of::<i16>());
        assert_eq!(align_of::<SignedValue>(), align_of::<i16>());
    }
}

#[cfg(test)]
mod default {
    use super::*;

    #[test]
    fn value_default_or_panic_builds_zero() {
        let value = EvenDefaultValue::default();

        assert_eq!(value.raw(), 0);
    }
}

#[cfg(test)]
mod core_groups {
    use super::*;

    #[test]
    fn value_keeps_only_core_bits() {
        let value = RawValue::Read | RawValue::Write;

        assert_eq!(value.count_ones(), 2);
        assert_no_method!(RawValue, to_be_bytes);
        assert_no_method!(RawValue, abs_diff);
    }
}

/// A nested domain that excludes the variants' union: the masks read raw
/// bits, and nothing but construction validates.
#[cfg(test)]
mod nested_domain {
    use super::*;

    #[test]
    fn masks_split_every_valid_value() {
        for value in nested_single_values() {
            assert_eq!(value.known_bits(), value.raw(), "{value:?}");
            assert_eq!(value.unknown_bits(), 0, "{value:?}");
            assert!(!value.contains_unknown_bits(), "{value:?}");
        }
    }

    #[test]
    fn from_bits_accepts_every_valid_value() {
        for value in nested_single_values() {
            let bits = value.raw();
            assert_eq!(
                NestedSingleValue::from_bits(bits),
                Some(value),
                "{bits}"
            );
        }
    }

    #[test]
    fn from_bits_rejects_known_bits_outside_the_domain() {
        let bits = 0b011;
        let result = NestedSingleValue::from_bits(bits);

        assert_eq!(result, None, "{bits:#b}");
    }

    #[test]
    fn from_bits_rejects_an_unknown_bit() {
        let bits = 0b1000;
        let result = NestedSingleValue::from_bits(bits);

        assert_eq!(result, None, "{bits:#b}");
    }

    #[test]
    fn from_bits_rejects_unknown_bits_the_domain_accepts() {
        let bits = 0b1001;
        let valid = OffThreeFlagValue::try_make(bits);
        let result = OffThreeFlagValue::from_bits(bits);

        assert!(valid.is_ok(), "{bits:#b}");
        assert_eq!(result, None, "{bits:#b}");
    }

    #[test]
    fn enum_from_bits_rejects_known_bits_outside_the_domain() {
        let bits = 0b011;
        let result = NestedSingle::from_bits(bits);

        assert_eq!(result, None, "{bits:#b}");
    }

    #[test]
    fn inline_from_bits_rejects_known_bits_outside_the_domain() {
        let bits = 0b101;
        let result = OffThreeInlineFlagValue::from_bits(bits);

        assert_eq!(result, None, "{bits:#b}");
    }

    #[test]
    fn facet_from_bits_rejects_known_bits_outside_the_domain() {
        let bits = 0b011;
        let result = <NestedSingleValue as FlagSet>::from_bits(bits);

        assert!(result.is_none(), "{bits:#b}");
    }

    #[test]
    fn from_bits_rejects_in_a_constant() {
        const REJECTED: Option<NestedSingleValue> =
            NestedSingleValue::from_bits(0b011);

        assert_eq!(REJECTED, None);
    }

    #[test]
    fn from_bits_retain_panics_outside_the_domain() {
        let bits = 0b011;

        assert_panics(|| NestedSingleValue::from_bits_retain(bits));
    }

    #[test]
    fn no_valid_value_is_all() {
        for value in nested_single_values() {
            assert!(!value.is_all(), "{value:?}");
            assert!(!value.is_exactly_all_known_bits(), "{value:?}");
        }
    }

    #[test]
    fn truncation_keeps_every_valid_value() {
        for value in nested_single_values() {
            assert_eq!(value.truncated(), value, "{value:?}");
        }
    }

    #[test]
    fn enum_iterators_yield_every_flag() {
        let values = NestedSingle::iter_values()
            .map(NestedSingleValue::raw)
            .collect::<Vec<_>>();

        assert_eq!(NestedSingle::iter().count(), 3);
        assert_eq!(
            values,
            [
                1,
                2,
                4
            ]
        );
    }

    #[test]
    fn flag_iterator_names_the_flag_of_a_valid_value() {
        let value = NestedSingleValue::B;
        let flags = value.iter_known_flags().collect::<Vec<_>>();
        let empty = NestedSingleValue::empty().iter_known_flags().count();

        assert_eq!(flags, [NestedSingle::B], "{value:?}");
        assert_eq!(empty, 0);
    }

    #[test]
    fn value_iterator_yields_a_valid_value_itself() {
        let value = NestedSingleValue::C;
        let values = value.iter().collect::<Vec<_>>();
        let empty = NestedSingleValue::empty().iter().count();

        assert_eq!(values, [value], "{value:?}");
        assert_eq!(empty, 0);
    }

    #[test]
    fn value_iterator_leaves_out_unknown_bits_invalid_alone() {
        let bits = 0b1001;
        let value = OffThreeFlagValue::try_make(bits);
        assert!(value.is_ok(), "{bits:#b}");
        let values = value.unwrap().iter().collect::<Vec<_>>();

        assert_eq!(values, [OffThreeFlagValue::Low], "{bits:#b}");
    }

    #[test]
    fn inline_value_iterator_leaves_out_unknown_bits_invalid_alone() {
        let bits = 0b1001;
        let value = OffThreeInlineFlagValue::try_make(bits);
        assert!(value.is_ok(), "{bits:#b}");
        let values = value.unwrap().iter().collect::<Vec<_>>();

        assert_eq!(values, [OffThreeInlineFlagValue::Low], "{bits:#b}");
    }

    #[test]
    fn value_iterator_yields_unknown_bits_valid_alone() {
        let bits = 0b11_0001;
        let value = OffThreeFlagValue::try_make(bits);
        assert!(value.is_ok(), "{bits:#b}");
        let values = value
            .unwrap()
            .iter()
            .map(OffThreeFlagValue::raw)
            .collect::<Vec<_>>();

        assert_eq!(
            values,
            [
                0b1,
                0b11_0000
            ]
        );
    }

    #[test]
    fn value_iterator_hint_allows_for_bits_left_out() {
        let value = OffThreeFlagValue::try_make(0b1001).unwrap();
        let ((least, most), left) = hint_after_first(value.iter());

        assert_eq!(left, 0);
        assert_eq!(least, 0);
        assert!(most.is_some_and(|it| left <= it), "{left} <= {most:?}");
    }

    #[test]
    fn from_bits_truncate_clears_unknown_bits_before_validating() {
        let bits = 0xff;
        let truncated = Thingy1Holder::from_bits_truncate(bits);

        assert_eq!(truncated.raw(), 0b111, "{bits:#x}");
    }
}

/// Flags that overlap or hold no bits follow the `bitflags` rule.
#[cfg(test)]
mod overlapping_flags {
    use super::*;

    #[test]
    fn display_names_a_flag_overlapping_a_named_one() {
        let value = OverlappingValue::from_bits_retain(0b101);

        assert_eq!(value.to_string(), "A | C");
    }

    #[test]
    fn flag_iterator_yields_a_flag_overlapping_a_named_one() {
        let value = OverlappingValue::from_bits_retain(0b101);
        let flags = value.iter_known_flags().collect::<Vec<_>>();

        assert_eq!(
            flags,
            [
                Overlapping::A,
                Overlapping::C
            ]
        );
    }

    #[test]
    fn value_iterator_yields_a_flag_overlapping_a_named_one() {
        let value = OverlappingValue::from_bits_retain(0b101);
        let values =
            value.iter().map(OverlappingValue::raw).collect::<Vec<_>>();

        assert_eq!(
            values,
            [
                0b1,
                0b101
            ]
        );
    }

    #[test]
    fn empty_value_names_no_zero_flag() {
        let empty = OverlappingValue::empty();

        assert_eq!(empty.to_string(), "");
        assert_eq!(empty.iter_known_flags().count(), 0);
        assert_eq!(empty.iter().count(), 0);
    }
}

/// Each iterator's `size_hint` bounds what it still yields.
#[cfg(test)]
mod size_hints {
    use super::*;

    #[test]
    fn item_iterator_counts_from_its_position() {
        let (hint, left) = hint_after_first(Thingy::iter());

        assert_eq!(hint, (left, Some(left)));
    }

    #[test]
    fn flag_iterator_bounds_the_flags_left() {
        let value = ThingyValue::from_bits_retain(0b1011);
        let ((least, most), left) = hint_after_first(value.iter_known_flags());

        assert!(least <= left, "{least} <= {left}");
        assert!(most.is_some_and(|it| left <= it), "{left} <= {most:?}");
    }

    #[test]
    fn value_iterator_bounds_the_values_left() {
        let value = ThingyValue::from_bits_retain(0b1011);
        let ((least, most), left) = hint_after_first(value.iter());

        assert!(least <= left, "{least} <= {left}");
        assert!(most.is_some_and(|it| left <= it), "{left} <= {most:?}");
    }
}

#[cfg(all(test, feature = "nightly"))]
mod nightly {
    use super::*;

    #[test]
    fn bitflag_negation_is_const() {
        assert_eq!(ENUM_NEGATED.raw(), 0b110);
        assert_eq!(VALUE_NEGATED.raw(), 0b110);
    }
}
