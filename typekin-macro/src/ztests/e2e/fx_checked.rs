#[cfg(feature = "nightly")]
use typekin::prelude::*;

use crate::*;

/// A friend operand that is not `Copy`.
pub(crate) struct Amount(pub(crate) u8);

pub(crate) fn amount(it: Amount) -> u8 {
    return it.0;
}

/// Validated: every operation can fail.
#[typekin::integral(
    without = konst,
    domain = ..=100,
    mapped = Math for amount(Amount),
)]
pub(crate) struct Share(u8);

/// Unvalidated `int`: rustc's checks are what can fail.
#[typekin::integral(without = konst)]
pub(crate) struct Plain(i32);

/// Without the `core_*` groups the operators keep their checked forms.
#[typekin::integral(
    without = [konst, core_bits, core_bytes, core_math],
)]
pub(crate) struct Bare(i32);

/// Unvalidated wrapping: `+` cannot fail, `/` can.
#[typekin::wrapping(without = konst, overlay = core_overflow)]
pub(crate) struct Cycle(u8);

/// `checked_all`: a checked form for every operation.
#[typekin::wrapping(without = konst, overlay = [checked_all, core_overflow])]
pub(crate) struct AllCycle(u8);

/// Under the `checked` overlay the operators report failure.
#[typekin::integral(without = konst, overlay = checked, domain = 1..=100)]
pub(crate) struct Reported(u8);

/// Operators that produce an `Option` of their own.
#[typekin::integral(without = konst, produce = Self::small(_) -> Option<u8>)]
pub(crate) struct Maybe(u8);

impl Maybe {
    pub(crate) fn small(raw: u8) -> Option<u8> {
        return (raw < 10).then_some(raw);
    }
}

/// `const` checked forms come with `const` operators.
#[typekin::integral]
pub(crate) struct ConstSum(u8);

#[cfg(feature = "nightly")]
pub(crate) const CONST_SUM: Option<ConstSum> =
    ConstSum::make(1).checked_add(ConstSum::make(2));

#[cfg(feature = "nightly")]
pub(crate) const CONST_OVERFLOW: Option<ConstSum> =
    ConstSum::make(u8::MAX).checked_add(ConstSum::make(1));
