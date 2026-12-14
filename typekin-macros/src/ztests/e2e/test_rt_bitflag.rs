use serde_test::{
    Configure,
    Readable,
    Token,
    assert_de_tokens_error,
    assert_tokens,
};
use typekin::rt::prelude::*;

use crate::fx_rt_bitflag::*;
use crate::*;

#[cfg(test)]
mod enum_traits {
    use super::*;

    #[test]
    fn required_items_describe_the_variants() {
        let flag = Perm::Write;
        assert_eq!(flag.name(), "Write");
        assert_eq!(flag.raw(), 0b010);
        assert_eq!(Perm::items().len(), 3);
        assert!(Perm::from_name("Exec").is_some(), "Exec");
        assert!(Perm::from_name("exec").is_none(), "exec");
    }

    #[test]
    fn all_holds_every_variant() {
        assert_eq!(Perm::all().bits(), 0b111);
        assert_eq!(Perm::all_unknown().bits(), !0b111);
    }

    #[test]
    fn iterators_walk_the_variants() {
        let names = Perm::iter().map(Perm::name).collect::<Vec<_>>();
        assert_eq!(
            names,
            [
                "Read",
                "Write",
                "Exec"
            ]
        );
        assert_eq!(Perm::iter_values().count(), 3);
    }

    #[test]
    fn operators_stay_generated() {
        let both = Perm::Read | Perm::Write;
        assert_eq!(both.bits(), 0b011);
        assert_eq!((!Perm::Read).bits(), 0b110);
    }
}

#[cfg(test)]
mod set_traits {
    use super::*;

    #[test]
    fn a_set_has_no_lossless_float_conversions() {
        assert_no_method!(PermValue, into_f32);
        assert_no_method!(PermValue, into_f64);
        type Targets = <PermValue as Typekin>::Conversions;
        assert_not_impl!(Targets: typekin::rt::Supports<f32>);
        assert_not_impl!(Targets: typekin::rt::Supports<f64>);
        let value = PermValue::from_bits_retain(u8::MAX);
        assert_eq!(value.into_u16(), u16::from(u8::MAX));
    }

    #[test]
    fn known_and_unknown_bits_split() {
        let value = PermValue::from_bits_retain(0b1001);
        assert_eq!(value.known_bits(), 0b001);
        assert_eq!(value.unknown_bits(), 0b1000);
        assert!(value.contains_unknown_bits(), "{value:?}");
        assert_eq!(PermValue::from_bits_truncate(0b1001).bits(), 0b001);
        assert!(PermValue::from_bits(0b1001).is_none(), "unknown bit");
    }

    #[test]
    fn set_algebra_combines_bits() {
        let (read, write) = (Perm::Read.into_value(), Perm::Write.into_value());
        let both = read.union(write);
        assert_eq!(both.bits(), 0b011);
        assert_eq!(both.intersection(read), read);
        assert_eq!(both.difference(read), write);
        assert_eq!(both.symmetric_difference(read), write);
        assert_eq!(both.complemented().bits(), 0b100);
        assert!(both.contains(Perm::Write), "{both:?}");
        assert!(!both.is_all(), "{both:?}");
    }

    #[test]
    fn mutating_methods_edit_in_place() {
        let mut value = PermValue::empty();
        value.insert(Perm::Exec.into_value());
        value.set(Perm::Read.into_value(), true);
        assert_eq!(value.bits(), 0b101);
        value.toggle(Perm::Exec.into_value());
        assert_eq!(value.bits(), 0b001);
        value.clear();
        assert!(value.is_empty(), "{value:?}");
    }

    #[test]
    fn into_flag_finds_a_single_variant() {
        let (one, two) = (Perm::Exec.into_value(), PermValue::all());
        assert!(matches!(one.into_flag(), Ok(Perm::Exec)), "{one:?}");
        assert_eq!(two.into_flag().unwrap_err(), two);
    }

    #[test]
    fn non_const_traits_suffice_as_generic_bounds() {
        let value = PermValue::from_bits_retain(0b101);
        assert_eq!(
            names(value),
            [
                "Read",
                "Exec"
            ],
            "{value:?}"
        );
        assert_eq!(
            variant_names::<Perm>(),
            [
                "Read",
                "Write",
                "Exec"
            ]
        );
    }

    #[test]
    fn private_enum_exports_its_value_type() {
        assert_eq!(
            mode_names(),
            [
                "Fast",
                "Safe"
            ]
        );
        assert_eq!(
            mode_variant_names(),
            [
                "Fast",
                "Safe"
            ]
        );
    }

    #[test]
    fn iterators_walk_the_flags() {
        let value = PermValue::from_bits_retain(0b1101);
        let names = value.iter_names().map(|(name, _)| name);
        assert_eq!(
            names.collect::<Vec<_>>(),
            [
                "Read",
                "Exec"
            ]
        );
        assert_eq!(value.iter_known_flags().count(), 2);
        assert_eq!(value.iter().count(), 3);
        assert_eq!(count_known(value), 2);
    }

    #[test]
    #[should_panic(expected = "SmallValue: value not in 0..=3")]
    fn from_bits_retain_validates() {
        let bits = 0b100;
        let _ = SmallValue::from_bits_retain(bits);
    }
}

#[cfg(test)]
mod text {
    use super::*;

    #[test]
    fn display_writes_names_then_bits() {
        let value = PermValue::from_bits_retain(0b1011);
        assert_eq!(value.to_string(), "Read | Write | 0x8");
    }

    #[test]
    fn display_writes_signed_bits_unsigned() {
        let value = SignedValue::from_bits_retain(0b0110);
        assert_eq!(value.to_string(), "0x6");
        assert_eq!(Signed::all().to_string(), "Low | High");
    }

    #[test]
    fn from_str_reads_names_and_bits() {
        let text = " Read | 0x8 ";
        let value = text.parse::<PermValue>().unwrap();
        assert_eq!(value.bits(), 0b1001);
    }

    #[test]
    fn from_str_rejects_unknown_names() {
        let (unknown, empty, hex) = ("Read | Nope", "Read ||", "0x");
        assert!(unknown.parse::<PermValue>().is_err(), "{unknown}");
        assert!(empty.parse::<PermValue>().is_err(), "{empty}");
        assert!(hex.parse::<PermValue>().is_err(), "{hex}");
    }

    #[test]
    fn serde_writes_and_reads_names() {
        let value = Small::A.into_value();
        assert_tokens(&value.readable(), &[Token::Str("A")]);
    }

    #[test]
    fn serde_reports_text_that_is_no_names_and_bits() {
        assert_de_tokens_error::<Readable<SmallValue>>(
            &[Token::Str("A | C")],
            "SmallValue: text not Small names and hex bits: A | C",
        );
    }

    #[test]
    fn serde_reports_an_unknown_name_for_the_enum() {
        assert_de_tokens_error::<Readable<Small>>(
            &[Token::Str("C")],
            "Small: unknown flag name: C",
        );
    }

    #[test]
    fn serde_revalidates() {
        assert_de_tokens_error::<Readable<SmallValue>>(
            &[Token::Str("0x8")],
            "SmallValue: value not in 0..=3: 0x8",
        );
    }
}

#[cfg(test)]
mod bounded {
    use super::*;
    use crate::fx_rt_int::span;

    #[test]
    fn domain_consts_publish_the_domain_through_the_runtime() {
        let (min, max) = span::<SmallValue>();
        assert_eq!((min, max), (0, 3));
        assert_eq!(<SmallValue as Bounded>::DOMAIN, "0..=3");
    }

    #[test]
    fn a_value_type_without_domain_consts_is_not_bounded() {
        assert_not_impl!(PermValue: Bounded);
    }
}

/// Without the runtime's traits in scope: what remains inherent.
#[cfg(test)]
mod inherent {
    use crate::fx_rt_bitflag::*;
    use crate::*;

    #[test]
    fn set_methods_are_no_inherent_methods_under_rt() {
        assert_no_method!(PermValue, union);
        assert_no_method!(PermValue, known_bits);
        assert_no_associated_fn!(PermValue, empty);
    }

    #[test]
    fn enum_functions_are_no_inherent_functions_under_rt() {
        assert_no_associated_fn!(Perm, items);
        assert_no_associated_fn!(Perm, from_name);
    }

    #[test]
    fn variant_constants_stay_inherent() {
        let value = PermValue::Exec;
        assert_eq!(value.raw(), 0b100);
    }
}
