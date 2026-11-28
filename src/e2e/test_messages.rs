use crate::fx_messages::*;
use crate::*;

#[cfg(test)]
mod failure_kinds {
    use super::*;

    #[test]
    #[should_panic(expected = "IntervalMs: value not in 200..=60000")]
    fn operator_result_names_the_value() {
        let lhs = IntervalMs::try_make(60000).unwrap();
        let rhs = IntervalMs::try_make(1000).unwrap();
        let _ = lhs + rhs;
    }

    #[test]
    #[should_panic(
        expected = "IntervalMs: operation result not in 200..=60000"
    )]
    fn forward_result_names_the_operation_result() {
        let lhs = IntervalMs::try_make(60000).unwrap();
        let rhs = IntervalMs::try_make(1000).unwrap();
        let _ = lhs.saturating_add(rhs);
    }

    #[test]
    #[should_panic(expected = "IntervalMs: map result not in 200..=60000")]
    fn map_names_the_map_result() {
        let value = IntervalMs::try_make(500).unwrap();
        let _ = value.map(|raw| raw + 100_000);
    }

    #[test]
    #[should_panic(expected = "Odd: default value rejected by is_odd")]
    fn default_or_panic_names_the_default_value() {
        let _ = Odd::default();
    }

    #[test]
    #[should_panic(expected = "Ticket: arithmetic overflow")]
    fn sequential_overflow_names_the_overflow() {
        let maximum = Ticket::make(u8::MAX);
        let _ = maximum + Ticket::make(1);
    }

    #[test]
    #[should_panic(expected = "Percent: zero cannot be stored")]
    fn non_zero_storage_names_the_zero() {
        let raw = 0;
        let _ = percent_blind_trust(raw);
    }

    #[test]
    #[should_panic(expected = "Name: text addition result rejected by is_name")]
    fn text_addition_names_the_addition_result() {
        let name = Name::try_from_str("ada").unwrap();
        let _ = name + "1";
    }

    #[test]
    #[should_panic(expected = "Name: friend value rejected by is_name")]
    fn untrusted_text_friend_names_the_friend_value() {
        let source = NameSource("Ada".to_string());
        let _ = Name::of(source);
    }

    #[test]
    #[should_panic(expected = "Word: default value rejected by is_name")]
    fn text_default_or_panic_names_the_default_value() {
        let _ = Word::default();
    }

    #[test]
    #[should_panic(expected = "PermValue: value not in ..=3")]
    fn bitflag_from_bits_retain_names_the_value_type() {
        let bits = 4;
        let _ = PermValue::from_bits_retain(bits);
    }
}

#[cfg(test)]
mod verdicts {
    use super::*;

    #[test]
    #[should_panic(expected = "EvenSmall: value rejected by is_even, is_small")]
    fn callbacks_are_named_by_their_last_segment() {
        let value = EvenSmall::try_make(4).unwrap();
        let _ = value + 1u8;
    }

    #[test]
    #[should_panic(
        expected = "EvenUpTo50: value not in ..=50 or rejected by is_even"
    )]
    fn domain_and_callbacks_are_both_named() {
        let value = EvenUpTo50::try_make(50).unwrap();
        let _ = value + 2u8;
    }

    #[test]
    #[should_panic(
        expected = "Proto: text addition result not in {\"tcp\", \"udp\"}"
    )]
    fn text_literal_set_is_named() {
        let proto = Proto::try_from_str("tcp").unwrap();
        let _ = proto + "x";
    }
}
