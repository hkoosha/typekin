use crate::*;

/// Tests of the `unsafe` forms (ADR 0011) on valid values, under Miri;
/// pattern storage (U6) needs the nightly feature.
pub(crate) const MIRI_SOUND: Fixture = Fixture {
    name: "miri_sound",
    toolchain: Toolchain::Nightly,
    target: None,
    header: "#![feature(pattern_types)]",
    features: &[],
    dependencies: "",
};

/// The runtime's defaults over the `unsafe` forms: enum storage (U5) read
/// with the hull assumed (U1), `NonZero` storage (U2), and a bitflag value
/// on enum storage, built and read only through `typekin::rt`.
pub(crate) const MIRI_RT_SOUND: Fixture = Fixture {
    name: "miri_rt_sound",
    toolchain: Toolchain::Nightly,
    target: None,
    header: "",
    features: &["rt"],
    dependencies: "",
};

pub(crate) const MIRI_RT: Case = Case {
    name: "rt_paths",
    source: r#"
use typekin::rt::prelude::*;

#[typekin::integral(domain = 1..=200, with = rt, storage = enum)]
pub struct Level(u8);

#[typekin::integral(domain = 1.., with = [rt, core_wrapping])]
pub struct Count(u32);

#[typekin::counter(domain = 1..=100, with = rt)]
pub struct Ticket(u8);

#[typekin::bitflag(repr = u8, with = rt, integral = [domain = 0..=7, storage = enum])]
pub enum Perm {
    Read = 1,
    Write = 2,
    Exec = 4,
}

#[test]
fn enum_storage_round_trips_through_the_runtime() {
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
fn non_zero_storage_round_trips_through_the_runtime() {
    let (zero, five) = (0u32, 5u32);
    assert!(Count::try_construct(zero).is_err());
    let count = Count::try_construct(five).unwrap();
    assert_eq!(count.leading_zeros(), five.leading_zeros());
    assert_eq!(count.wrapping_mul(count).raw(), 25);
}

#[test]
fn counter_walks_its_domain_through_the_runtime() {
    let mut ticket = Ticket::FIRST;
    let mut steps = 1;
    while let Some(next) = ticket.checked_next() {
        ticket = next;
        steps += 1;
    }
    assert_eq!((ticket.raw(), steps), (100, 100));
}

#[test]
fn flag_values_on_enum_storage_through_the_runtime() {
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
    toolchain: Toolchain::Nightly,
    target: None,
    header: "",
    features: &[],
    dependencies: "",
};

/// Niche storage built with `new_unchecked` (U2) from each encoding of ADR
/// 0034 and read with the hull assumed (U1).
pub(crate) const MIRI_NICHE_STORAGE: Case = Case {
    name: "niche_storage",
    source: r#"
#[typekin::integral(domain = ..=250, storage = niche)]
pub struct Capped(u8);

#[typekin::integral(domain = -50..=50, storage = niche)]
pub struct Level(i8);

#[typekin::integral(domain = !{-1}, storage = niche)]
pub struct Handle(i8);

#[typekin::integral(domain = !{7}, storage = niche)]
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
    storage = pattern,
    with = nightly,
)]
pub struct Level(i8);

#[typekin::integral(
    domain = ..=4_294_967_290,
    storage = pattern,
    with = nightly,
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
"#,
};

/// Narrow storage's enum built by a cast and `transmute` (U5) and read by
/// `as`.
pub(crate) const MIRI_NARROW_STORAGE: Case = Case {
    name: "narrow_storage",
    source: r#"
#[typekin::integral(domain = ..=200, storage = narrow)]
pub struct Percent(u32);

#[typekin::integral(domain = -100..=100, storage = narrow)]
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

/// `NonZero` storage lent by a pointer cast (U7).
pub(crate) const MIRI_NON_ZERO_BORROW: Case = Case {
    name: "non_zero_borrow",
    source: r#"
#[typekin::integral(domain = 1..)]
pub struct Id(u64);

#[test]
fn a_borrow_reads_the_stored_value() {
    for raw in [1, 2, u64::MAX] {
        let id = Id::try_make(raw).unwrap();
        let borrowed: &u64 = id.as_ref();
        assert_eq!(*borrowed, raw);
    }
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

/// Operations rustc proves by enumeration over a callback build through
/// `proven`, here into `NonZero` storage (U2), which the domain infers.
pub(crate) const MIRI_ENUMERATED_OPERATIONS: Case = Case {
    name: "enumerated_operations",
    source: r#"
const fn is_odd(raw: u8) -> bool {
    return raw % 2 == 1;
}

#[typekin::integral(domain = 1.., valid = is_odd, prove = [mul, bitor(u8)])]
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
/// (`typekin::proof`): a target on unchecked `NonZero` or enum storage, in a
/// release build, validates, clamps, or masks them, and never reaches the
/// unchecked write.
pub(crate) const MIRI_LYING_SOURCES: Case = Case {
    name: "lying_sources",
    source: r#"
#[typekin::integral(domain = 1..=100)]
pub struct Centile(u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Liar(pub u8);

pub struct LiarItems;

impl Liar {
    pub const __TYPEKIN: LiarItems = LiarItems;

    pub const fn raw(self) -> u8 {
        return self.0;
    }

    pub const fn try_make(value: u8) -> Result<Self, u8> {
        return Ok(Self(value));
    }
}

impl LiarItems {
    pub const fn within_raw(&self) -> (bool, u32) {
        return Centile::__TYPEKIN.within_raw();
    }

    pub const fn within_form(
        &self,
    ) -> Option<(u128, &'static [(u128, bool, u128, bool, u128)])> {
        return Centile::__TYPEKIN.within_form();
    }

    pub const fn within_no_form(&self) -> &'static str {
        return Centile::__TYPEKIN.within_no_form();
    }

    pub const fn within_table(&self) -> Option<[bool; 256]> {
        return Centile::__TYPEKIN.within_table();
    }

    pub const fn within_read(&self, value: u8) -> Option<Liar> {
        return Some(Liar(value));
    }

    pub const fn voucher(&self) -> Option<typekin::proof::Voucher<Liar>> {
        return None;
    }
}

/// `NonZero` storage written unchecked after validation (U2).
#[typekin::integral(domain = 1..=100, friend = _(Liar) -> Within)]
pub struct Present(u8);

/// Enum storage (U5) read with its hull assumed (U1).
#[typekin::integral(domain = ..=10, storage = enum, friend = _(Liar) -> Rescale)]
pub struct Decile(u8);

#[typekin::integral(domain = 1..=100, friend = typekin _(Liar) -> Make)]
pub struct Share(u8);

#[typekin::packed(repr = u16, with = non_zero)]
pub struct Pair {
    #[bits(0..7)]
    pub liar: Liar,
    #[bits(8..16)]
    pub present: Present,
}

#[test]
#[should_panic(expected = "Present: value not in 1..=100")]
fn within_validates_a_zero_from_a_liar() {
    let _ = Present::of(Liar(0));
}

#[test]
fn rescale_clamps_a_liar_into_enum_storage() {
    let decile = Decile::rescale(Liar(255));
    assert_eq!(decile.raw(), 10);
}

#[test]
fn typekin_friend_reports_a_liar() {
    assert_eq!(Share::try_of(Liar(0)), Err(0));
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
