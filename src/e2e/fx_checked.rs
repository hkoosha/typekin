use crate::*;

/// A friend operand that is not `Copy`.
pub(crate) struct Amount(pub(crate) u8);

pub(crate) fn amount(it: Amount) -> u8 {
    return it.0;
}

/// Validated: every operation can fail.
#[typekin::integral(
    konst = none,
    domain = ..=100,
    friend = amount(Amount) -> Math,
)]
pub(crate) struct Share(u8);

/// Unvalidated `int`: rustc's checks are what can fail.
#[typekin::integral(konst = none)]
pub(crate) struct Plain(i32);

/// Without `core_int` the operators keep their checked forms.
#[typekin::integral(konst = none, without = core_int)]
pub(crate) struct Bare(i32);

/// Unvalidated wrapping: `+` cannot fail, `/` can.
#[typekin::wrapping(konst = none)]
pub(crate) struct Cycle(u8);

/// `checked_all`: a checked form for every operation.
#[typekin::wrapping(konst = none, with = checked_all)]
pub(crate) struct AllCycle(u8);

/// Checked forms removed one by one.
#[typekin::integral(
    konst = none,
    domain = ..=100,
    without = [fn_checked_add, fn_checked_rotate_left],
)]
pub(crate) struct Trimmed(u8);

/// Below `panic_at = anything` the operators report failure.
#[typekin::integral(konst = none, panic_at = nothing, domain = 1..=100)]
pub(crate) struct Reported(u8);

/// Operators that produce an `Option` of their own.
#[typekin::integral(konst = none, produce = Self::small(_) -> Option<u8>)]
pub(crate) struct Maybe(u8);

impl Maybe {
    pub(crate) fn small(raw: u8) -> Option<u8> {
        return (raw < 10).then_some(raw);
    }
}

/// `const` checked forms come with `const` operators.
#[typekin::integral(konst = nightly)]
pub(crate) struct ConstSum(u8);

pub(crate) const CONST_SUM: Option<ConstSum> =
    ConstSum::make(1).checked_add(ConstSum::make(2));

pub(crate) const CONST_OVERFLOW: Option<ConstSum> =
    ConstSum::make(u8::MAX).checked_add(ConstSum::make(1));
