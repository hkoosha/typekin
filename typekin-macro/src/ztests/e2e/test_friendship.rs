use crate::fx_friendship::*;
use crate::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs_from_friend_with_constructor_capability() {
        let document = Document::of(Reader { id: 7 });

        assert_eq!(document_id(&document), 7);
        assert_eq!(document_access(&document), 0b001);

        let document = Document::of(Writer { id: 13 });

        assert_eq!(document_id(&document), 13);
        assert_eq!(document_access(&document), 0b010);
    }

    #[test]
    fn constructs_from_its_relation() {
        let document = Document::of(DocumentParts {
            id: 11,
            access: 0b100,
        });

        assert_eq!(
            (document_id(&document), document_access(&document)),
            (11, 0b100)
        );
    }

    #[test]
    fn constructor_self_alias_grants_target() {
        let document = Document::of(make_document(17, 0b011));

        assert_eq!(
            (document_id(&document), document_access(&document)),
            (17, 0b011)
        );
    }

    #[test]
    fn friendship_consumes_its_friend() {
        let reader = Reader { id: 23 };

        let document = Document::of(reader);

        assert_eq!(
            (document_id(&document), document_access(&document)),
            (23, 0b001)
        );
    }

    #[test]
    fn repeated_source_merges_into_one_friend() {
        let value = 4;
        let source = qualified_sources::Source(value);
        let constructed = QualifiedTarget::of(source);
        assert_eq!(qualified_value(&constructed), value + 1, "{value}");

        let source = qualified_sources::Source(value);
        let converted = qualified_friend_bit(source);
        assert_eq!(converted, value + 1, "{value}");
    }

    #[test]
    fn friends_generate_constructor_for_the_relationship() {
        let _ = Direct::of(DirectParts);
    }

    #[test]
    fn constructor_module_contains_friendship_and_constructor_implementations()
    {
        let _ = ScopedDocument::of(ScopedDocumentParts);
    }

    #[test]
    fn constructor_const_scope_contains_its_implementations() {
        let _ = ConstDocument::of(ConstDocumentParts);
    }

    #[test]
    fn wildcard_capability_bounds_preserve_owned_qualified_conversion() {
        let drops = std::rc::Rc::new(std::cell::Cell::new(0));
        let source = InspectorSource {
            text: String::from("owned inspector title"),
            lifetime: SourceLifetime(std::rc::Rc::clone(&drops)),
        };
        let pointer = source.text.as_ptr();
        let capacity = source.text.capacity();
        assert_eq!(drops.get(), 0);
        let title = inspect(source);
        assert_eq!(title, "owned inspector title");
        assert_eq!(title.as_ptr(), pointer);
        assert_eq!(title.capacity(), capacity);
        assert_eq!(drops.get(), 1);
    }

    #[test]
    fn self_scope_exposes_the_friendship_protocol() {
        requires_self_scoped_seal(SelfScopedParts);
        let _ = SelfScoped::of(SelfScopedParts);
    }

    #[test]
    fn crate_rooted_friend_paths_resolve_from_the_protocol_module() {
        let value = 5;

        let converted = rooted_friend_inspect(rooted_sources::Source(value));
        let constructed = RootedTarget::of(rooted_sources::Source(value));

        assert_eq!(converted, value * 3, "{value}");
        assert_eq!(rooted_value(&constructed), value * 3, "{value}");
    }

    #[test]
    fn conversion_names_the_capability_method() {
        let reading = 42;

        let converted = sensor_into_value()(Sensor(reading));

        assert_eq!(converted, reading, "{reading}");
    }

    #[test]
    fn value_is_the_capability_conversion_result() {
        let reading = 42;
        let convert: fn(Sensor) -> u16 = sensor_into_value();

        let converted = convert(Sensor(reading));
        let gauge = Gauge::of(Sensor(reading));

        assert_eq!(converted, reading, "{reading}");
        assert_eq!(gauge_value(&gauge), reading, "{reading}");
    }

    #[test]
    fn relation_converts_into_another_value_type() {
        let relation = 7u8;

        let widened = Widened::of(relation);

        assert_eq!(widened_count(&widened), 7, "{relation}");
    }

    #[test]
    fn friend_converts_into_another_value_type() {
        let count = 300;

        let widened = Widened::of(Tick(count));

        assert_eq!(widened_count(&widened), count, "{count}");
    }
}

/// `scope = self`: the protocol sits beside the item, its default trait
/// names prefixed by the item's name.
#[cfg(test)]
mod self_scope {
    use super::*;

    #[test]
    fn two_protocols_share_a_module() {
        let level = 3;

        let volume = beside::Volume::of(beside::Knob(level));
        let balance = beside::Balance::of(beside::Knob(level));

        assert_eq!(beside::volume_level(&volume), level, "{level}");
        assert_eq!(beside::balance_level(&balance), level, "{level}");
    }

    #[test]
    fn traits_carry_the_item_name() {
        let level = 5;

        let volume = beside::volume_convert(beside::Knob(level));
        let balance = beside::balance_convert(level);

        assert_eq!(volume, level, "{level}");
        assert_eq!(balance, level, "{level}");
    }
}

/// `scope = name`: the protocol sits one module below the item, and what
/// the item's module names still resolves.
#[cfg(test)]
mod module_scope {
    use super::*;

    #[test]
    fn super_paths_resolve_from_the_item_module() {
        let raw = 4;

        let target = anchored::Anchored::of(Outer(raw));

        assert_eq!(anchored::anchored_value(&target), raw + 1, "{raw}");
    }

    #[test]
    fn self_paths_resolve_from_the_item_module() {
        let raw = 4;

        let target = anchored::Anchored::of(anchored::Inner(raw));

        assert_eq!(anchored::anchored_value(&target), raw + 2, "{raw}");
    }

    #[test]
    fn private_item_keeps_of_callable_from_its_module() {
        let raw = 4;

        let value = private_scoped_value(Outer(raw));

        assert_eq!(value, raw + 1, "{raw}");
    }

    #[test]
    fn primitive_relation_resolves() {
        let on = true;

        let light = Light::of(Switch(on));

        assert_eq!(light_on(&light), on, "{on}");
    }

    #[test]
    fn prelude_relation_resolves() {
        let content = Some(9);

        let drawer = Drawer::of(Slot(content));

        assert_eq!(drawer_content(&drawer), content, "{content:?}");
    }

    #[test]
    fn value_type_resolves_from_the_item_module() {
        let celsius = -12;

        let climate = Climate::of(Thermometer(celsius));

        assert_eq!(climate_celsius(&climate), celsius, "{celsius}");
    }
}

/// `try_of` beside `of` without the `checked` overlay.
#[cfg(test)]
mod try_of {
    use super::*;

    #[test]
    fn accepts_a_valid_friend() {
        let probe = Probe(7);

        let level = Level::try_of(probe);

        assert_eq!(level.map(Level::raw), Ok(7), "{probe:?}");
    }

    #[test]
    fn reports_the_rejected_raw_value() {
        let probe = Probe(11);

        let level = Level::try_of(probe);

        assert_eq!(level.unwrap_err(), 11, "{probe:?}");
    }

    #[test]
    #[should_panic(expected = "Level: value not in 1..=10")]
    fn of_still_panics_on_an_invalid_friend() {
        let probe = Probe(11);

        let _ = Level::of(probe);
    }

    #[test]
    fn reports_the_named_error() {
        let probe = Probe(0);

        let grade = Grade::try_of(probe);

        assert_eq!(grade.unwrap_err(), GradeError::Invalid(0), "{probe:?}");
    }

    #[test]
    fn typed_friend_reports_the_rejected_raw_value() {
        let sample = SampleValue::make(200);

        let percent = Percent::try_of(sample);

        assert_eq!(percent.unwrap_err(), Some(200), "{sample:?}");
    }

    #[test]
    fn typed_friend_accepts_a_valid_value() {
        let sample = SampleValue::make(42);

        let percent = Percent::try_of(sample);

        assert_eq!(percent.map(Percent::raw), Ok(42), "{sample:?}");
    }

    #[test]
    fn float_friend_reports_the_converted_value() {
        let raw = 2.5f32;

        let ratio = Ratio::try_of(raw);

        assert_eq!(ratio.unwrap_err(), 2.5, "{raw}");
    }

    #[test]
    fn float_friend_accepts_a_valid_value() {
        let raw = 0.5f32;

        let ratio = Ratio::try_of(raw);

        assert_eq!(ratio.map(Ratio::raw), Ok(0.5), "{raw}");
    }
}

/// Primitive friends cast with `as` only where no conversion is written,
/// and a wider `Make` friend's value is range-tested before the cast.
#[cfg(test)]
mod primitive_friends {
    use super::*;

    #[test]
    fn written_conversion_constructs() {
        let raw = 3u8;

        let doubled = Doubled::of(raw);

        assert_eq!(doubled.raw(), 6, "{raw}");
    }

    #[test]
    fn written_conversion_compares() {
        let doubled = Doubled::try_make(6).unwrap();

        assert!(doubled == 3u8, "{doubled:?}");
    }

    #[test]
    fn wider_value_that_fits_constructs() {
        let raw = 7u64;

        let narrow = Narrow::of(raw);

        assert_eq!(narrow.raw(), 7, "{raw}");
    }

    #[test]
    #[should_panic(expected = "Narrow: value not in ..=10")]
    fn wider_value_is_not_truncated() {
        let _ = Narrow::of(0x1_0000_0007u64);
    }

    #[test]
    fn try_of_rejects_a_wider_value() {
        let raw = 0x1_0000_0007u64;

        let narrow = Narrow::try_of(raw);

        assert_eq!(narrow.unwrap_err(), None, "{raw}");
    }

    #[test]
    fn checked_signed_friend_rejects_a_negative_that_casts_in_domain() {
        assert_eq!(CheckedNarrow::try_of(-255i16).unwrap_err(), None);
        assert_eq!(CheckedNarrow::try_of(1i16).map(CheckedNarrow::raw), Ok(1));
    }

    #[test]
    fn checked_narrowing_and_default_report_the_rejected_raw_value() {
        assert_eq!(CheckedNarrow::try_of(11i16).unwrap_err(), Some(11));
        assert_eq!(CheckedNarrow::try_of(11u8).unwrap_err(), 11);
    }
}

/// What `try_of` reports for a friend whose value may not fit the raw type:
/// a value that does not fit is told apart from one that fits but is invalid,
/// also where casting it would give a valid value.
#[cfg(test)]
mod narrowing_friends {
    use super::*;

    #[test]
    fn narrowing_friend_that_does_not_fit_has_no_raw_value() {
        let raw = -255i16;

        let narrow = MixedNarrow::try_of(raw);

        assert_eq!(narrow.unwrap_err(), None, "{raw}");
    }

    #[test]
    fn narrowing_friend_that_fits_reports_the_rejected_raw_value() {
        let raw = 11i16;

        let narrow = MixedNarrow::try_of(raw);

        assert_eq!(narrow.unwrap_err(), Some(11), "{raw}");
    }

    #[test]
    fn narrowing_friend_accepts_a_valid_value() {
        let raw = 1i16;

        let narrow = MixedNarrow::try_of(raw);

        assert_eq!(narrow.map(MixedNarrow::raw), Ok(1), "{raw}");
    }

    #[test]
    fn mapped_friend_beside_a_narrowing_one_reports_the_plain_raw_value() {
        let probe = Probe(11);

        let narrow = MixedNarrow::try_of(probe);

        assert_eq!(narrow.unwrap_err(), 11, "{probe:?}");
    }

    #[test]
    fn named_error_reports_a_value_that_does_not_fit() {
        let raw = -255i16;

        let error = NamedNarrow::try_of(raw).unwrap_err();

        assert_eq!(error, NamedNarrowError::Unrepresentable, "{raw}");
        assert_eq!(error.message(), "NamedNarrow: value not in 1..=10");
        assert_eq!(error.to_string(), "NamedNarrow: value not in 1..=10");
    }

    #[test]
    fn named_error_reports_a_value_that_fits_but_is_invalid() {
        let raw = 11i16;

        let error = NamedNarrow::try_of(raw).unwrap_err();

        assert_eq!(error, NamedNarrowError::Invalid(11), "{raw}");
    }

    #[test]
    fn named_error_without_validation_reports_the_first_overflow() {
        let raw = 256u64;

        let error = CheckedCount::try_of(raw).unwrap_err();

        assert_eq!(error, CheckedCountError::Unrepresentable, "{raw}");
    }

    #[test]
    fn named_error_without_validation_accepts_the_last_fitting_value() {
        let raw = 255u64;

        let count = CheckedCount::try_of(raw);

        assert_eq!(count.map(CheckedCount::raw), Ok(255), "{raw}");
    }

    #[test]
    fn typekin_friend_that_does_not_fit_has_no_raw_value() {
        // Cast to `u8`, it would be a valid 7.
        let sample = WideSample::make(263);

        let narrow = FromWide::try_of(sample);

        assert_eq!(narrow.unwrap_err(), None, "{sample:?}");
    }

    #[test]
    fn typekin_friend_that_fits_reports_the_rejected_raw_value() {
        let sample = WideSample::make(11);

        let narrow = FromWide::try_of(sample);

        assert_eq!(narrow.unwrap_err(), Some(11), "{sample:?}");
    }
}

#[cfg(test)]
mod mapped_returns {
    use super::*;

    #[test]
    fn a_wider_return_that_is_valid_constructs() {
        let elapsed = Elapsed(1000);

        let minutes = Minutes::try_of(elapsed);

        assert_eq!(minutes.map(Minutes::raw), Ok(1000), "{elapsed:?}");
    }

    #[test]
    fn a_wider_return_that_fits_reports_the_rejected_raw_value() {
        let elapsed = Elapsed(1001);

        let minutes = Minutes::try_of(elapsed);

        assert_eq!(minutes.unwrap_err(), Some(1001), "{elapsed:?}");
    }

    #[test]
    fn a_wider_return_that_does_not_fit_has_no_raw_value() {
        // Cast to `u16`, it would be a valid 0.
        let elapsed = Elapsed(65_536);

        let minutes = Minutes::try_of(elapsed);

        assert_eq!(minutes.unwrap_err(), None, "{elapsed:?}");
    }

    #[test]
    #[should_panic(expected = "Minutes: value not in ..=1000")]
    fn of_panics_on_a_wider_return_that_does_not_fit() {
        let _ = Minutes::of(Elapsed(65_536));
    }

    #[test]
    fn checked_reports_a_wider_return_that_does_not_fit() {
        let elapsed = Elapsed(65_536);

        let minutes = CheckedMinutes::try_of(elapsed);

        assert_eq!(minutes.unwrap_err(), None, "{elapsed:?}");
    }

    #[test]
    fn without_validation_only_a_return_that_does_not_fit_is_rejected() {
        let (last, overflow) = (Elapsed(65_535), Elapsed(65_536));

        let fits = AnyMinutes::try_of(last);
        let rejected = AnyMinutes::try_of(overflow);

        assert_eq!(fits.map(AnyMinutes::raw), Ok(65_535), "{last:?}");
        assert_eq!(rejected.unwrap_err(), None, "{overflow:?}");
    }

    #[test]
    fn a_named_error_reports_a_negative_return_as_unrepresentable() {
        // Cast to `u8`, it would be a valid 1.
        let offset = Offset(-255);

        let position = Position::try_of(offset);

        assert_eq!(
            position.unwrap_err(),
            PositionError::Unrepresentable,
            "{offset:?}",
        );
    }

    #[test]
    fn a_narrower_return_takes_part_in_operators() {
        let (total, step) = (Total::make(300), Step(5));

        assert_eq!((total + step).raw(), 305, "{total:?} + {step:?}");
        assert_eq!(Total::try_of(step).map(Total::raw), Ok(5), "{step:?}");
    }
}

#[cfg(all(test, target_pointer_width = "64"))]
mod pointer_width_64 {
    use super::*;

    #[test]
    fn usize_is_not_an_implicit_u32_friend() {
        // The probe becomes ambiguous if any token grants this friendship.
        trait Probe<Marker> {
            fn probe() {}
        }
        impl<T> Probe<()> for T {}
        impl<T, Token> Probe<(Token,)> for T where
            T: typekin::facet::TryMake<crate::fx_facet::Plain, Token>
        {
        }
        let _ = <usize as Probe<_>>::probe;
    }

    #[test]
    fn explicit_usize_friend_accepts_the_last_fitting_value() {
        let last = u32::MAX as usize;
        assert_eq!(Word::of(last).raw(), u32::MAX);
        assert_eq!(Word::try_of(last).map(Word::raw), Ok(u32::MAX));
    }

    #[test]
    fn explicit_usize_friend_reports_the_first_overflow() {
        let overflow = u32::MAX as usize + 1;
        let rejected = Word::try_of(overflow);
        assert_eq!(rejected.unwrap_err(), None);
    }

    #[test]
    #[should_panic(expected = "Word: value rejected")]
    fn explicit_usize_friend_panics_on_the_first_overflow() {
        let overflow = u32::MAX as usize + 1;
        let _ = Word::of(overflow);
    }
}

#[cfg(all(test, feature = "nightly"))]
mod nightly {
    use super::*;

    #[test]
    fn constant_evaluation_reports_a_value_that_does_not_fit() {
        const REJECTED: Result<ConstNarrow, Option<u8>> =
            ConstNarrow::try_of(-255i16);

        assert_eq!(REJECTED.unwrap_err(), None);
    }
}
