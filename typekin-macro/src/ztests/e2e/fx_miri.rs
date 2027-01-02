use crate::*;

/// Tests of the `unsafe` forms (ADR 0011) on valid values, under Miri. They run
/// with [`ALWAYS_UNSAFE`], so the types need no overlay for it.
pub(crate) const MIRI_SOUND: Fixture = Fixture {
    name: "miri_sound",
    toolchain: Toolchain::Nightly,
    target: None,
    header: "",
    features: &[],
    dependencies: "",
};

/// Pattern storage (U6) also needs the `nightly` feature, which would make the
/// types of [`MIRI_SOUND`] nightly ones too.
pub(crate) const MIRI_PATTERN: Fixture = Fixture {
    name: "miri_pattern",
    header: "#![feature(pattern_types)]",
    features: &["nightly"],
    ..MIRI_SOUND
};

/// The facet module's defaults over the `unsafe` forms: enum storage (U5) read
/// with the hull assumed (U1), `NonZero` storage (U2), and a bitflag value
/// on enum storage, built and read only through `typekin::facet`.
pub(crate) const MIRI_FACET: Case = Case {
    name: "facet_paths",
    source: r#"
use typekin::facet::prelude::*;
use typekin::facet::Typekin;

#[typekin::integral(domain = 1..=200, overlay = enum_storage)]
pub struct Level(u8);

#[typekin::integral(domain = 1.., overlay = core_overflow)]
pub struct Count(u32);

#[typekin::counter(domain = 1..=100)]
pub struct Ticket(u8);

#[typekin::bitflag(repr = u8, integral = [domain = 0..=7, overlay = enum_storage])]
pub enum Perm {
    Read = 1,
    Write = 2,
    Exec = 4,
}

#[test]
fn enum_storage_round_trips_through_the_facet() {
    for raw in u8::MIN..=u8::MAX {
        let level = Level::try_construct(raw).map(Typekin::raw);
        let valid = (1..=200).contains(&raw);
        assert_eq!(level, if valid { Ok(raw) } else { Err(raw) });
        if let Ok(level) = Level::try_construct(raw) {
            assert_eq!(level.count_ones(), raw.count_ones());
            let sum = raw.checked_add(raw).filter(|it| *it <= 200);
            assert_eq!(level.checked_add(level).map(Typekin::raw), sum);
        }
    }
}

#[test]
fn non_zero_storage_round_trips_through_the_facet() {
    let (zero, five) = (0u32, 5u32);
    assert!(Count::try_construct(zero).is_err());
    let count = Count::try_construct(five).unwrap();
    assert_eq!(count.leading_zeros(), five.leading_zeros());
    assert_eq!(count.wrapping_mul(count).raw(), 25);
}

#[test]
fn counter_walks_its_domain_through_the_facet() {
    let mut ticket = Ticket::FIRST;
    let mut steps = 1;
    while let Some(next) = ticket.checked_next() {
        ticket = next;
        steps += 1;
    }
    assert_eq!((ticket.raw(), steps), (100, 100));
}

#[test]
fn flag_values_on_enum_storage_through_the_facet() {
    for bits in 0..=7u8 {
        let value = PermValue::from_bits_retain(bits);
        assert_eq!(value.complemented().bits(), !bits & 7);
        assert_eq!(value.iter_known_flags().count(), bits.count_ones() as usize);
    }
}
"#,
};

/// The negative control: a value outside what a read assumes.
pub(crate) const MIRI_UNDEFINED: Fixture = Fixture {
    name: "miri_undefined",
    ..MIRI_SOUND
};

/// Niche storage built with `new_unchecked` (U2) from each encoding of ADR
/// 0034 and read with the hull assumed (U1).
pub(crate) const MIRI_NICHE_STORAGE: Case = Case {
    name: "niche_storage",
    source: r#"
#[typekin::integral(domain = ..=250, overlay = niche_storage)]
pub struct Capped(u8);

#[typekin::integral(domain = -50..=50, overlay = niche_storage)]
pub struct Level(i8);

#[typekin::integral(domain = !{-1}, overlay = niche_storage)]
pub struct Handle(i8);

#[typekin::integral(domain = !{7}, overlay = niche_storage)]
pub struct Gapped(u8);

#[test]
fn every_unsigned_value_round_trips() {
    for raw in u8::MIN..=u8::MAX {
        let capped = Capped::try_make(raw).map(Capped::raw);
        let gapped = Gapped::try_make(raw).map(Gapped::raw);
        assert_eq!(capped, if raw <= 250 { Ok(raw) } else { Err(raw) });
        assert_eq!(gapped, if raw != 7 { Ok(raw) } else { Err(raw) });
    }
}

#[test]
fn every_signed_value_round_trips() {
    for raw in i8::MIN..=i8::MAX {
        let level = Level::try_make(raw).map(Level::raw);
        let handle = Handle::try_make(raw).map(Handle::raw);
        let expected = match (-50..=50).contains(&raw) {
            true => Ok(raw),
            false => Err(raw),
        };
        assert_eq!(level, expected);
        assert_eq!(handle, if raw != -1 { Ok(raw) } else { Err(raw) });
    }
}
"#,
};

/// Pattern storage built and read with `transmute` (U6).
pub(crate) const MIRI_PATTERN_STORAGE: Case = Case {
    name: "pattern_storage",
    source: r#"
#[typekin::integral(
    domain = -50..=50 & !{7},
    overlay = [pattern_storage, unsafe],
)]
pub struct Level(i8);

#[typekin::integral(
    domain = ..=4_294_967_290,
    overlay = [pattern_storage, unsafe],
)]
pub struct Reading(u32);

#[test]
fn every_value_round_trips() {
    for raw in i8::MIN..=i8::MAX {
        let level = Level::try_make(raw).map(Level::raw);
        let expected = match (-50..=50).contains(&raw) && raw != 7 {
            true => Ok(raw),
            false => Err(raw),
        };
        assert_eq!(level, expected);
    }
}

#[test]
fn hull_edges_round_trip() {
    for raw in [0, 1, 4_294_967_289, 4_294_967_290] {
        let reading = Reading::try_make(raw).map(Reading::raw);
        assert_eq!(reading, Ok(raw));
    }
    let past = Reading::try_make(u32::MAX).map(Reading::raw);
    assert_eq!(past, Err(u32::MAX));
    assert_eq!(Some(Reading::try_make(5).unwrap()).map(Reading::raw), Some(5));
}
"#,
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

/// Results that are proven valid are written without a check.
#[typekin::saturating(domain = -5..=5)]
pub struct Tilt(i8);

fn tilt(raw: i8) -> Tilt {
    return Tilt::try_make(raw).unwrap();
}

#[test]
fn saturated_results_match_the_primitive() {
    for lhs in -5..=5 {
        for rhs in -5..=5 {
            let clamp = |it: i8| it.clamp(-5, 5);
            assert_eq!((tilt(lhs) + tilt(rhs)).raw(), clamp(lhs + rhs));
            assert_eq!((tilt(lhs) - tilt(rhs)).raw(), clamp(lhs - rhs));
            assert_eq!((tilt(lhs) * tilt(rhs)).raw(), clamp(lhs * rhs));
        }
    }
}
"#,
};

/// Narrow storage's enum built by a cast and `transmute` (U5) and read by
/// `as`.
pub(crate) const MIRI_NARROW_STORAGE: Case = Case {
    name: "narrow_storage",
    source: r#"
#[typekin::integral(domain = ..=200, overlay = narrow_storage)]
pub struct Percent(u32);

#[typekin::integral(domain = -100..=100, overlay = narrow_storage)]
pub struct Tilt(i64);

#[test]
fn every_unsigned_value_round_trips() {
    for raw in 0..=300 {
        let percent = Percent::try_make(raw).ok().map(Percent::raw);
        assert_eq!(percent, (raw <= 200).then_some(raw));
    }
}

#[test]
fn every_signed_value_round_trips() {
    for raw in -200..=200 {
        let tilt = Tilt::try_make(raw).ok().map(Tilt::raw);
        assert_eq!(tilt, (-100..=100).contains(&raw).then_some(raw));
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

/// Proven `sequential` and `int` operations: `unchecked_*` (U3).
pub(crate) const MIRI_PROVEN_OPERATIONS: Case = Case {
    name: "proven_operations",
    source: r#"
#[typekin::sequential(domain = 1..=1000)]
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

#[typekin::integral(domain = -1000..=1000)]
pub struct Swing(i32);

fn swing(raw: i32) -> Swing {
    return Swing::try_make(raw).unwrap();
}

#[test]
fn int_operations_match_the_primitive() {
    for (lhs, rhs) in [(-1000, 0), (-10, 100), (999, 1), (0, -1000)] {
        assert_eq!((swing(lhs) + swing(rhs)).raw(), lhs + rhs);
        assert_eq!((swing(lhs) * swing(rhs)).raw(), lhs * rhs);
        assert_eq!((swing(rhs) - swing(lhs)).raw(), rhs - lhs);
    }
}
"#,
};

/// Operations under your own function that the compiler finds closed build
/// through `proven`, here into `NonZero` storage (U2). `plain_storage` keeps it:
/// a hull this small would otherwise get enum storage, whose writes check.
pub(crate) const MIRI_ENUMERATED_OPERATIONS: Case = Case {
    name: "enumerated_operations",
    source: r#"
const fn is_odd(raw: u8) -> bool {
    return raw % 2 == 1;
}

#[typekin::integral(
    domain = 1.. & self::is_odd(_),
    overlay = plain_storage,
)]
pub struct Odd(u8);

#[test]
fn enumerated_operations_match_the_primitive() {
    for lhs in (1..=u8::MAX).step_by(2) {
        for rhs in (1..=u8::MAX).step_by(34) {
            let odd = Odd::try_make(lhs).unwrap();
            let other = Odd::try_make(rhs).unwrap();
            assert_eq!((odd * other).raw(), lhs.wrapping_mul(rhs));
            assert_eq!((odd | rhs).raw(), lhs | rhs);
        }
    }
}
"#,
};

/// A `sequential` sum whose proof would remove the overflow check (U3) on
/// valid operands, over a visible field: values set through it reach the
/// checked arithmetic, never `unchecked_add`.
pub(crate) const MIRI_VISIBLE_FIELD: Case = Case {
    name: "visible_field",
    source: r#"
#[typekin::sequential(domain = 0..=100)]
pub struct P(pub u8);

#[test]
#[should_panic(expected = "P: arithmetic overflow")]
fn a_sum_set_through_the_field_overflows() {
    let (lhs, rhs) = (P(200), P(200));
    let _ = lhs + rhs;
}
"#,
};

/// Sources that publish a domain their values break and do not vouch for it
/// (`typekin::proof`): in a release build, a `friend` one is checked
/// before unchecked storage, and a packed field is masked.
pub(crate) const MIRI_LYING_SOURCES: Case = Case {
    name: "lying_sources",
    source: r#"
#[typekin::integral(domain = 1..=100)]
pub struct Centile(u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Liar(pub u8);

impl typekin::proof::IntKin for Liar {
    const DOMAIN: typekin::proof::IntDomain<Self> = {
        let copied = <Centile as typekin::proof::IntKin>::DOMAIN;
        typekin::proof::IntDomain::of_unsigned(copied.bits())
            .with_form(match copied.form() {
                Ok(form) => form,
                Err(_) => panic!("a range has a form"),
            })
            .with_table(copied.table().unwrap())
    };
}

impl Liar {
    pub const fn raw(self) -> u8 {
        return self.0;
    }

    pub const fn try_make(value: u8) -> Result<Self, u8> {
        return Ok(Self(value));
    }
}

/// `NonZero` storage written unchecked after validation (U2), which
/// `plain_storage` keeps instead of enum storage.
#[typekin::integral(domain = 1..=100, overlay = plain_storage, friend = Within for Liar)]
pub struct Present(u8);

/// Enum storage (U5) read with its hull assumed (U1).
#[typekin::integral(domain = ..=10, overlay = enum_storage, friend = Rescale for Liar)]
pub struct Decile(u8);

#[typekin::packed(repr = u16, overlay = non_zero)]
pub struct Pair {
    #[bits(0..7)]
    pub liar: Liar,
    #[bits(8..16)]
    pub present: Present,
}

#[test]
fn within_constructs_a_valid_value_from_a_liar() {
    for raw in [1, 100] {
        assert_eq!(Present::of(Liar(raw)).raw(), raw);
    }
}

#[test]
#[should_panic(expected = "Present: value not in 1..=100")]
fn within_validates_a_zero_from_a_liar() {
    let _ = Present::of(Liar(0));
}

#[test]
#[should_panic(expected = "Decile: value outside the published domain of Liar")]
fn rescale_rejects_a_liar() {
    let _ = Decile::rescale(Liar(255));
}

/// The liar's 8 bits are masked to its 7-bit window, so `present`, on the
/// `NonZero` record's other bits, keeps its value.
#[test]
fn packed_masks_a_lying_field_to_its_window() {
    let present = Present::try_make(1).unwrap();
    let pair = Pair::make(PairValues { liar: Liar(0xFF), present });
    assert_eq!((pair.liar().raw(), pair.present().raw()), (0x7F, 1));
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
