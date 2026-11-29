use crate::*;

/// Tests of the `unsafe` forms (ADR 0039) on valid values, under Miri.
pub(crate) const MIRI_SOUND: Fixture = Fixture {
    name: "miri_sound",
    toolchain: Toolchain::Nightly,
    target: None,
    header: "",
    dependencies: "",
};

/// The negative control: a value outside what a read assumes.
pub(crate) const MIRI_UNDEFINED: Fixture = Fixture {
    name: "miri_undefined",
    toolchain: Toolchain::Nightly,
    target: None,
    header: "",
    dependencies: "",
};

/// Enum storage built with `transmute` (U5).
pub(crate) const MIRI_ENUM_STORAGE: Case = Case {
    name: "enum_storage",
    source: r#"
#[typekin::integral(domain = -50..=50)]
pub struct Level(i8);

#[test]
fn every_value_round_trips() {
    for raw in i8::MIN..=i8::MAX {
        let level = Level::try_make(raw).map(Level::raw);
        let expected = match (-50..=50).contains(&raw) {
            true => Ok(raw),
            false => Err(raw),
        };
        assert_eq!(level, expected);
    }
}
"#,
};

/// `NonZero` storage built with `new_unchecked` (U2) and read with the
/// hull assumed (U1).
pub(crate) const MIRI_NON_ZERO_STORAGE: Case = Case {
    name: "non_zero_storage",
    source: r#"
#[typekin::integral(domain = 1..=100_000)]
pub struct Count(u32);

#[test]
fn valid_values_round_trip() {
    for raw in [1, 2, 99_999, 100_000] {
        let count = Count::try_make(raw).map(Count::raw);
        assert_eq!(count, Ok(raw));
    }
    assert_eq!(Count::try_make(0).map(Count::raw), Err(0));
    assert_eq!(Count::try_make(100_001).map(Count::raw), Err(100_001));
}
"#,
};

/// `NonZero` storage, also inside `Wrapping`, lent by a pointer cast (U7).
pub(crate) const MIRI_NON_ZERO_BORROW: Case = Case {
    name: "non_zero_borrow",
    source: r#"
#[typekin::integral(domain = 1..)]
pub struct Id(u64);

#[typekin::integral(profile = wrapping {}, with = non_zero)]
pub struct Turn(u16);

#[test]
fn a_borrow_reads_the_stored_value() {
    for raw in [1, 2, u64::MAX] {
        let id = Id::try_make(raw).unwrap();
        let borrowed: &u64 = id.as_ref();
        assert_eq!(*borrowed, raw);
    }
}

#[test]
fn a_borrow_through_wrapping_reads_the_stored_value() {
    for raw in [1, 2, u16::MAX] {
        let turn = Turn::try_make(raw).unwrap();
        let borrowed: &u16 = turn.as_ref();
        assert_eq!(*borrowed, raw);
    }
}
"#,
};

/// Proven operations: `unchecked_*` (U3) and a division whose divisor is
/// assumed (U4).
pub(crate) const MIRI_PROVEN_OPERATIONS: Case = Case {
    name: "proven_operations",
    source: r#"
#[typekin::integral(enforcement = strict, domain = 1..=1000)]
pub struct Score(i32);

fn score(raw: i32) -> Score {
    return Score::try_make(raw).unwrap();
}

#[test]
fn sums_match_the_primitive() {
    for (lhs, rhs) in [(1, 1), (1, 999), (500, 500)] {
        assert_eq!((score(lhs) + score(rhs)).raw(), lhs + rhs);
    }
}

#[test]
fn quotients_match_the_primitive() {
    for (lhs, rhs) in [(1, 1), (1000, 1), (1000, 7), (3, 1000)] {
        let quotient = Score::try_make(lhs / rhs);
        if let Ok(expected) = quotient {
            assert_eq!(score(lhs) / score(rhs), expected);
        }
    }
}
"#,
};

/// A read of a value outside the hull it assumes (U1) is undefined.
pub(crate) const MIRI_READ_OUTSIDE: Case = Case {
    name: "read_outside",
    source: r#"
#[typekin::integral(domain = 1..=1000, without = non_zero)]
pub struct Reading(u32);

#[test]
fn reads_a_transmuted_value() {
    // SAFETY: none; Miri must report the broken assumption.
    let reading = unsafe { ::core::mem::transmute::<u32, Reading>(5000) };
    assert_eq!(reading.raw(), 5000);
}
"#,
};
