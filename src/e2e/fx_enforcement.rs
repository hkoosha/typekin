use crate::*;

/// `strict` checks rustc's preconditions first; `core_int` for the
/// forwards, `range` for `Step`.
#[typekin::integral(
    konst = none,
    enforcement = strict,
    with = [core_int, range],
)]
pub(crate) struct StrictInt(i32);

/// `strict` on a wrapping profile: only division by zero to check.
#[typekin::wrapping(konst = none, enforcement = strict)]
pub(crate) struct StrictPhase(u8);

/// `strict` below `anything`: overflow still panics, typekin's first.
#[typekin::integral(konst = none, enforcement = strict, panic_at = overflow)]
pub(crate) struct StrictGauge(i8);

/// `strict` beside `nothing` acts as `invariant`: every failure is
/// reported.
#[typekin::integral(konst = none, enforcement = strict, panic_at = nothing)]
pub(crate) struct StrictTally(u8);

/// The `invariant` counterpart of `StrictInt`, whose overflow rustc checks.
#[typekin::integral(konst = none, with = core_int)]
pub(crate) struct PlainInt(i32);

/// `strict` over a domain without `MIN`: negation, `abs`, and the same-type
/// arithmetic cannot overflow, so typekin tests nothing first.
#[typekin::integral(
    konst = none,
    enforcement = strict,
    domain = -100..=100,
    with = core_int,
)]
pub(crate) struct StrictScore(i32);

/// `sequential` over a domain without 0, with division: it tests nothing
/// first.
#[typekin::sequential(konst = none, with = math_div, domain = 1..=1000)]
pub(crate) struct NonZeroTicket(u32);

/// `lax` validation: debug builds, as tests build, still check.
#[typekin::integral(konst = none, enforcement = lax, domain = ..=100)]
pub(crate) struct LaxPercent(u8);

/// `lax` beside `sequential`: its overflow check is guarded too.
#[typekin::sequential(konst = none, enforcement = lax)]
pub(crate) struct LaxTicket(u8);

/// A `lax` counter: `checked_next` reports what `next` would only check
/// with debug assertions.
#[typekin::counter(konst = none, enforcement = lax, domain = ..=100)]
pub(crate) struct LaxLap(u8);

/// A `lax` domain that would narrow the lossless conversions.
#[typekin::integral(konst = none, enforcement = lax, domain = ..=255)]
pub(crate) struct LaxByte(u16);

/// The `invariant` counterpart of `LaxByte`.
#[typekin::integral(konst = none, domain = ..=255)]
pub(crate) struct NarrowByte(u16);

/// A `lax` NaN-free float.
#[typekin::float(konst = none, enforcement = lax, domain = 0.0..=1.0)]
pub(crate) struct LaxShare(f64);

/// A `lax` field, read back through its own guarded constructor; `const`
/// as the record's reads are.
#[typekin::integral(enforcement = lax, domain = ..=9)]
pub(crate) struct LaxLevel(u8);

#[typekin::packed(repr = u16)]
pub(crate) struct LaxRecord {
    #[bits(0..8)]
    pub(crate) level: LaxLevel,
    #[bits(8..16)]
    pub(crate) data: u8,
}

/// `strict` text: index arguments are checked before the `String`
/// operation would panic on them, with typekin's message.
#[typekin::text(enforcement = strict)]
pub(crate) struct StrictWord(String);

/// The same text at the default `invariant`: the `String` operation panics
/// with its own message.
#[typekin::text]
pub(crate) struct PlainWord(String);

/// `lax` text: `+` validates only with debug assertions.
#[typekin::text(enforcement = lax, domain = {"a", "ab"})]
pub(crate) struct LaxWord(String);
