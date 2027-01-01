use typekin::prelude::*;

use crate::fx_parts::*;
use crate::*;

/// Every part can be removed alone, and the rest still works.
#[cfg(test)]
mod without {
    use core::fmt::{
        Binary,
        Debug,
        Display,
        LowerExp,
        LowerHex,
        Octal,
        UpperExp,
        UpperHex,
    };
    use core::hash::Hash;
    use core::ops::{
        Add,
        AddAssign,
        BitAnd,
        BitAndAssign,
        BitOr,
        BitXor,
        Div,
        Mul,
        Neg,
        Not,
        Rem,
        Shl,
        ShlAssign,
        Shr,
        Sub,
        SubAssign,
    };
    use core::str::FromStr;

    use serde::Serialize;
    use serde::de::DeserializeOwned;

    use super::*;

    #[test]
    fn one_trait_is_removed() {
        assert_not_impl!(NoDebug: Debug);
        assert_not_impl!(NoHash: Hash);
        assert_not_impl!(NoOrd: Ord);
        assert_not_impl!(NoBinary: Binary);
        assert_not_impl!(NoOctal: Octal);
        assert_not_impl!(NoLowerHex: LowerHex);
        assert_not_impl!(NoUpperHex: UpperHex);
        assert_not_impl!(NoLowerExp: LowerExp);
        assert_not_impl!(NoUpperExp: UpperExp);
        assert_not_impl!(NoFromStr: FromStr);
        assert_not_impl!(NoAsRef: AsRef<i16>);
        assert_not_impl!(NoDisplay: Display);
        assert_not_impl!(NoSerialize: Serialize);
        assert_not_impl!(NoDeserialize: DeserializeOwned);
    }

    #[test]
    fn its_neighbors_stay() {
        assert_eq!(format!("{:o}", NoBinary::try_make(8).unwrap()), "10");
        assert_eq!(format!("{:x}", NoUpperHex::try_make(10).unwrap()), "a");
        assert_eq!(format!("{:e}", NoUpperExp::try_make(10).unwrap()), "1e1");
        assert_eq!(i32::from(NoTryInto::try_make(7).unwrap()), 7);
        assert_eq!(u8::try_from(NoInto::try_make(7).unwrap()), Ok(7));
        assert!(NoOrd::try_make(1).unwrap() < NoOrd::try_make(2).unwrap());
    }

    #[test]
    fn a_conversion_goes_with_its_methods() {
        assert_not_impl!(i32: From<NoInto>);
        assert_no_method!(NoInto, into_i32);
        assert_not_impl!(u8: TryFrom<NoTryInto>);
        assert_no_method!(NoTryInto, try_into_u8);
    }

    #[test]
    fn a_method_group_is_removed() {
        assert_no_method!(NoCoreBits, count_ones);
        assert_no_method!(NoCoreBytes, to_be_bytes);
        assert_no_method!(NoCoreMath, abs);
        assert_no_method!(NoCoreWrapping, wrapping_add);
        assert_no_method!(NoCoreSaturating, saturating_add);
        assert_no_method!(NoCoreOverflowing, overflowing_add);
        assert_no_method!(NoCoreStrict, strict_add);
        assert_not_impl!(NoMap: TryMap);
    }

    #[test]
    fn an_operator_goes_with_every_right_hand_side() {
        assert_not_impl!(NoAdd: Add<NoAdd>);
        assert_not_impl!(NoAdd: Add<i16>);
        assert_not_impl!(NoSub: Sub<NoSub>);
        assert_not_impl!(NoMul: Mul<NoMul>);
        assert_not_impl!(NoDiv: Div<NoDiv>);
        assert_not_impl!(NoRem: Rem<NoRem>);
        assert_not_impl!(NoNeg: Neg);
        assert_not_impl!(NoBitAnd: BitAnd<NoBitAnd>);
        assert_not_impl!(NoBitOr: BitOr<NoBitOr>);
        assert_not_impl!(NoBitXor: BitXor<NoBitXor>);
        assert_not_impl!(NoNot: Not);
        assert_not_impl!(NoShl: Shl<u32>);
        assert_not_impl!(NoShr: Shr<u32>);
    }

    #[test]
    fn an_operator_goes_with_its_assignment_and_checked_form() {
        assert_not_impl!(NoAdd: AddAssign<NoAdd>);
        assert_no_method!(NoAdd, checked_add);
        assert_not_impl!(NoShl: ShlAssign<u32>);
        assert_no_method!(NoShl, checked_shl);
    }

    #[test]
    fn an_assignment_is_removed_without_its_operator() {
        let two = NoAddAssign::try_make(2).unwrap();
        let mut difference = two + two;
        difference -= two;

        assert_eq!(difference, two);
        assert_not_impl!(NoAddAssign: AddAssign<NoAddAssign>);
        assert_not_impl!(NoShlAssign: ShlAssign<u32>);
        assert_eq!((NoShlAssign::try_make(2).unwrap() << 1).raw(), 4);
    }

    #[test]
    fn one_clamping_constructor_is_removed() {
        assert_no_associated_fn!(NoMakeClamped, make_clamped);
        assert_no_associated_fn!(NoFromF64Clamped, from_f64_clamped);
        assert_eq!(NoFromF64Clamped::make_clamped(5000).raw(), 1000);
        let clamped = NoMakeClamped::from_f64_clamped(-5000.0);
        assert_eq!(clamped.unwrap().raw(), -1000);
    }

    #[test]
    fn operators_between_two_values_are_removed() {
        assert_not_impl!(NoSelfMath: Add<NoSelfMath>);
        assert_not_impl!(NoSelfBit: BitAnd<NoSelfBit>);
        assert_eq!((NoSelfMath::try_make(2).unwrap() + 1i16).raw(), 3);
        assert_eq!((NoSelfBit::try_make(3).unwrap() & 1i16).raw(), 1);
    }

    #[test]
    fn a_group_removes_all_of_its_parts() {
        assert_not_impl!(NoMathOps: Add<NoMathOps>);
        assert_not_impl!(NoMathOps: Neg);
        assert_not_impl!(NoBitOps: BitAnd<NoBitOps>);
        assert_not_impl!(NoBitOps: Shr<u32>);
        assert_not_impl!(NoAssignOps: SubAssign<NoAssignOps>);
        assert_not_impl!(NoAssignOps: BitAndAssign<NoAssignOps>);
        assert_no_associated_fn!(NoClamped, make_clamped);
        assert_no_associated_fn!(NoClamped, from_f64_clamped);
        assert_not_impl!(NoNumberFormat: Binary);
        assert_not_impl!(NoNumberFormat: UpperExp);
        assert_no_method!(NoCoreMethods, count_ones);
        assert_no_method!(NoCoreMethods, abs);
        assert_not_impl!(i32: From<NoConversions>);
        assert_not_impl!(NoConversions: AsRef<i16>);
        assert_not_impl!(NoSerde: Serialize);
        assert_not_impl!(NoSerde: DeserializeOwned);
    }
}

#[cfg(test)]
mod order {
    use super::*;

    #[test]
    fn a_feature_after_a_role_turns_it_on_again() {
        let id = FormattedId::make(10);

        assert_eq!(format!("{id:x} {id:b} {id:e}"), "a 1010 1e1");
        assert_not_impl!(FormattedId: PartialOrd);
    }

    #[test]
    fn a_role_after_a_feature_turns_it_off() {
        assert_not_impl!(PlainId: core::fmt::LowerHex);
        assert_not_impl!(PlainId: core::fmt::LowerExp);
    }

    #[test]
    fn a_macro_with_its_own_overlay_applies_a_feature_after_it() {
        assert!(SortedId::make(1) < SortedId::make(2));
        assert_not_impl!(SortedId: core::fmt::LowerHex);
    }
}

/// Your own impl of a part that is removed.
#[cfg(test)]
mod own_impls {
    use core::hash::{
        BuildHasher as _,
        BuildHasherDefault,
    };
    use std::collections::hash_map::DefaultHasher;

    use serde::Serialize;
    use serde::de::DeserializeOwned;
    use serde_test::Configure as _;

    use super::*;

    fn own(raw: u8) -> Own {
        return Own::try_make(raw).unwrap();
    }

    #[test]
    fn own_impls_replace_the_generated_ones() {
        let hasher = BuildHasherDefault::<DefaultHasher>::default();

        assert_eq!(format!("{:?}", own(3)), "own 3");
        assert_eq!(hasher.hash_one(own(2)), hasher.hash_one(own(3)));
        assert_eq!("#7".parse::<Own>(), Ok(own(7)));
        assert_eq!("7".parse::<Own>(), Err(()));
        assert_eq!(own(70) + own(50), own(100));
    }

    #[test]
    fn own_ord_sorts_beside_the_generated_partial_ord() {
        let mut values = [
            own(3),
            own(1),
            own(2),
        ];
        values.sort();

        assert!(own(1) < own(2));
        assert_eq!(
            values.map(Own::raw),
            [
                1,
                2,
                3
            ]
        );
    }

    #[test]
    fn own_equality_of_a_text_replaces_the_generated_one() {
        let lower = Caseless::from(String::from("abc"));
        let upper = Caseless::from(String::from("ABC"));

        assert!(lower == upper);
        assert_not_impl!(Caseless: PartialEq<str>);
    }

    #[test]
    fn half_of_serde_can_be_removed() {
        assert_not_impl!(WriteOnly: DeserializeOwned);
        assert_not_impl!(ReadOnly: Serialize);
        serde_test::assert_ser_tokens(
            &WriteOnly::from(String::from("a")),
            &[serde_test::Token::Str("a")],
        );
        serde_test::assert_de_tokens(
            &ReadOnly::try_make(0x0102).unwrap(),
            &[serde_test::Token::U16(0x0102)],
        );
    }

    #[test]
    fn own_equality_of_a_packed_type_replaces_the_generated_one() {
        let first = ReadOnly::try_make(0x0102).unwrap();
        let second = ReadOnly::try_make(0x0302).unwrap();

        assert!(first == second);
        assert!(first < second);
    }

    #[test]
    fn nested_without_removes_operators_and_half_of_serde() {
        assert_not_impl!(ModeValue: core::ops::Not);
        assert_not_impl!(Mode: core::ops::Not);
        assert_not_impl!(ModeValue: core::ops::BitXor<ModeValue>);
        assert_not_impl!(Mode: core::ops::BitXor<Mode>);
        assert_not_impl!(ModeValue: DeserializeOwned);
        assert_eq!((Mode::Read | Mode::Write).raw(), 3);
        serde_test::assert_ser_tokens(
            &(Mode::Read | Mode::Write).compact(),
            &[serde_test::Token::U8(3)],
        );
    }
}
