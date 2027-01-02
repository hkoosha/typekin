use serde_test::{
    Configure,
    Readable,
    Token,
    assert_de_tokens_error,
    assert_tokens,
};
use typekin::facet::Typekin;
use typekin::prelude::*;

use crate::fx_facet_bitflag::*;
use crate::*;

#[cfg(test)]
mod enum_traits {
    use super::*;

    #[test]
    fn required_items_describe_the_variants() {
        let flag = Perm::Write;
        assert_eq!(FlagEnum::name(flag), "Write");
        assert_eq!(FlagEnum::raw(flag), 0b010);
        assert_eq!(<Perm as FlagEnum>::items().len(), 3);
        assert!(Perm::from_name("Exec").is_some(), "Exec");
        assert!(Perm::from_name("exec").is_none(), "exec");
    }

    #[test]
    fn all_holds_every_variant() {
        assert_eq!(<Perm as FlagEnum>::all().bits(), 0b111);
        assert_eq!(<Perm as FlagEnum>::all_unknown().bits(), !0b111);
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
        assert_not_impl!(Targets: typekin::facet::Supports<f32>);
        assert_not_impl!(Targets: typekin::facet::Supports<f64>);
        let value = PermValue::from_bits_retain(u8::MAX);
        assert_eq!(IntoU16::into_u16(value), u16::from(u8::MAX));
    }

    #[test]
    fn known_and_unknown_bits_split() {
        let value = <PermValue as FlagSet>::from_bits_retain(0b1001);
        assert_eq!(FlagSet::known_bits(value), 0b001);
        assert_eq!(FlagSet::unknown_bits(value), 0b1000);
        assert!(FlagSet::contains_unknown_bits(value), "{value:?}");
        let known = <PermValue as FlagSet>::from_bits_truncate(0b1001);
        assert_eq!(FlagSet::bits(known), 0b001);
        let unknown = <PermValue as FlagSet>::from_bits(0b1001);
        assert!(unknown.is_none(), "unknown bit");
    }

    #[test]
    fn set_algebra_combines_bits() {
        let read = FlagEnum::into_value(Perm::Read);
        let write = FlagEnum::into_value(Perm::Write);
        let both = FlagSet::union(read, write);
        assert_eq!(FlagSet::bits(both), 0b011);
        assert_eq!(FlagSet::intersection(both, read), read);
        assert_eq!(FlagSet::difference(both, read), write);
        assert_eq!(FlagSet::symmetric_difference(both, read), write);
        assert_eq!(FlagSet::complemented(both).bits(), 0b100);
        assert!(both.contains(Perm::Write), "{both:?}");
        assert!(!FlagSet::is_all(both), "{both:?}");
    }

    #[test]
    fn mutating_methods_edit_in_place() {
        let mut value = <PermValue as FlagSet>::empty();
        FlagSet::insert(&mut value, Perm::Exec.into_value());
        FlagSet::set(&mut value, Perm::Read.into_value(), true);
        assert_eq!(value.bits(), 0b101);
        FlagSet::toggle(&mut value, Perm::Exec.into_value());
        assert_eq!(value.bits(), 0b001);
        FlagSet::clear(&mut value);
        assert!(FlagSet::is_empty(value), "{value:?}");
    }

    #[test]
    fn into_flag_finds_a_single_variant() {
        let (one, two) = (Perm::Exec.into_value(), PermValue::all());
        let flag = FlagSet::into_flag(one);
        assert!(matches!(flag, Ok(Perm::Exec)), "{one:?}");
        assert_eq!(FlagSet::into_flag(two).unwrap_err(), two);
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
        let _ = <SmallValue as FlagSet>::from_bits_retain(bits);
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
        let text = "Read | 0x8";
        let value = text.parse::<PermValue>().unwrap();
        assert_eq!(value.bits(), 0b1001);
    }

    #[test]
    fn from_str_rejects_unknown_names() {
        let (unknown, empty, hex) = ("Read | Nope", "Read ||", "0x");
        let signed = "0x+1";
        assert!(unknown.parse::<PermValue>().is_err(), "{unknown}");
        assert!(empty.parse::<PermValue>().is_err(), "{empty}");
        assert!(hex.parse::<PermValue>().is_err(), "{hex}");
        assert!(signed.parse::<PermValue>().is_err(), "{signed}");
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
mod extremes {
    use super::*;

    #[test]
    fn publishes_the_accepted_domain_with_facet() {
        let domain = SmallValue::DOMAIN;

        assert_eq!(domain.min().unwrap().raw(), 0);
        assert_eq!(domain.max().unwrap().raw(), 3);
        assert_eq!(domain.domain_dsl(), Some("0..=3"));
    }
}

/// Without the facet module's traits in scope: what remains inherent.
#[cfg(test)]
mod inherent {
    use crate::fx_facet_bitflag::*;
    use crate::*;

    #[test]
    fn non_const_flag_functions_need_their_traits() {
        assert_no_method!(PermValue, iter_known_flags);
        assert_no_associated_fn!(Perm, iter);
        assert_no_associated_fn!(Perm, from_name);
    }

    #[test]
    fn variant_constants_stay_inherent() {
        let value = PermValue::Exec;
        assert_eq!(value.raw(), 0b100);
    }
}

/// Without the facet module's traits in scope, and without const traits: the
/// `const` methods are inherent.
#[cfg(all(test, not(feature = "nightly")))]
mod stable_inherent {
    use crate::fx_facet_bitflag::*;
    use crate::*;

    #[test]
    fn set_algebra_is_inherent_and_const() {
        const EMPTY: PermValue = PermValue::empty();
        const READ: PermValue = EMPTY.union(PermValue::Read);
        const KNOWN: u8 = READ.known_bits();

        assert_eq!(KNOWN, 0b001);
    }

    #[test]
    fn enum_items_are_inherent_and_const() {
        const FLAGS: &[Perm] = Perm::items();

        assert_eq!(FLAGS[1].name(), "Write");
    }
}

/// With the feature `nightly` the facet module's traits are `const`, so the
/// shared methods work in constants.
#[cfg(all(test, feature = "nightly"))]
mod nightly {
    use super::*;

    #[test]
    fn set_algebra_is_const() {
        const READ: PermValue = PermValue::empty().union(PermValue::Read);
        const KNOWN: u8 = READ.known_bits();

        assert_eq!(KNOWN, 0b001);
    }

    #[test]
    fn enum_items_are_const() {
        const FLAGS: &[Perm] = Perm::items();

        assert_eq!(FLAGS[1].name(), "Write");
    }
}
