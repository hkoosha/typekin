use crate::*;

/// The generated operators of `u8` and `i8`-backed types over every operand
/// pair, run by `test_asserted`: with debug assertions on, so `proven`'s
/// `debug_assert!` sees every result a proof lets through, and overflow
/// checks off, so `int` wraps as a release build does. With
/// [`ALWAYS_UNSAFE`], so the sweep also reaches `unchecked_*` (ADR 0011, U3).
pub(crate) const PROOF_SWEEP: Fixture = Fixture {
    name: "proof_sweep",
    toolchain: Toolchain::Nightly,
    target: None,
    header: "",
    features: &[],
    dependencies: "",
};

/// The crate of [`SWEEP_CONTROL`], in safe code: with `unsafe`, the control would already fail when it reads its invalid operand, whose range
/// the read assumes, and never reach the closure proof.
pub(crate) const PROOF_SWEEP_CONTROL: Fixture = Fixture {
    name: "proof_sweep_control",
    ..PROOF_SWEEP
};

/// The helpers every sweep case calls.
pub(crate) const SWEEP: Case = Case {
    name: "sweep",
    source: r#"
use std::cell::Cell;
use std::fmt::Debug;
use std::ops::{
    Add,
    BitAnd,
    BitOr,
    BitXor,
    Div,
    Mul,
    Neg,
    Rem,
    Shl,
    Shr,
    Sub,
};
use std::panic::{
    AssertUnwindSafe,
    catch_unwind,
};
use std::sync::Once;

thread_local! {
    /// Set while an operation runs: its expected panics stay silent.
    static QUIET: Cell<bool> = const { Cell::new(false) };
}

/// The panic hook, which prints every panic outside an operation.
fn silence_operations() {
    static HOOK: Once = Once::new();
    HOOK.call_once(|| {
        let printing = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if !QUIET.get() {
                printing(info);
            }
        }));
    });
}

/// The types `make` accepts among `raws`.
pub fn members<R, T>(
    make: impl Fn(R) -> Result<T, R>,
    raws: impl IntoIterator<Item = R>,
) -> Vec<T> {
    return raws.into_iter().filter_map(|it| make(it).ok()).collect();
}

/// Shift amounts, past the bit width included.
pub fn amounts() -> Vec<u32> {
    return (0..16).collect();
}

/// `op` on every pair of `lefts` and `rights`: a result must be `valid`,
/// and a panic (overflow, a rejected result, division by zero) must not
/// be a proof's `debug_assert!` ("typekin … violated").
pub fn pairs<L, R, T>(
    lefts: &[L],
    rights: &[R],
    op: impl Fn(L, R) -> T,
    valid: impl Fn(&T) -> bool,
) where
    L: Copy + Debug,
    R: Copy + Debug,
    T: Debug,
{
    silence_operations();
    for &lhs in lefts {
        for &rhs in rights {
            QUIET.set(true);
            let result = catch_unwind(AssertUnwindSafe(|| op(lhs, rhs)));
            QUIET.set(false);
            match result {
                Ok(result) => assert!(
                    valid(&result),
                    "{lhs:?} with {rhs:?} gives the invalid {result:?}"
                ),
                Err(payload) => {
                    let message = payload
                        .downcast_ref::<&str>()
                        .map(|it| it.to_string())
                        .or_else(|| payload.downcast_ref::<String>().cloned())
                        .unwrap_or_default();
                    assert!(
                        !message.contains("violated"),
                        "{lhs:?} with {rhs:?}: {message}"
                    );
                }
            }
        }
    }
}

/// `op` on every value.
pub fn each<T, U>(
    values: &[T],
    op: impl Fn(T) -> U,
    valid: impl Fn(&U) -> bool,
) where
    T: Copy + Debug,
    U: Debug,
{
    pairs(values, &[()], |it, ()| op(it), valid);
}

/// `+` and `-` of two values.
pub fn additive<T>(
    values: &[T],
    valid: impl Fn(&T) -> bool + Copy,
) where
    T: Copy + Debug + Add<Output = T> + Sub<Output = T>,
{
    pairs(values, values, |lhs, rhs| lhs + rhs, valid);
    pairs(values, values, |lhs, rhs| lhs - rhs, valid);
}

/// `*` and `/` of two values.
pub fn multiplicative<T>(
    values: &[T],
    valid: impl Fn(&T) -> bool + Copy,
) where
    T: Copy + Debug + Mul<Output = T> + Div<Output = T>,
{
    pairs(values, values, |lhs, rhs| lhs * rhs, valid);
    pairs(values, values, |lhs, rhs| lhs / rhs, valid);
}

/// `-x`.
pub fn negation<T>(
    values: &[T],
    valid: impl Fn(&T) -> bool,
) where
    T: Copy + Debug + Neg<Output = T>,
{
    each(values, |it| -it, valid);
}

/// Every binary operator of `int` and `wrapping`: of two values, of a
/// value and a raw right-hand side, and the shifts.
pub fn every_operator<T, R>(
    values: &[T],
    raws: &[R],
    valid: impl Fn(&T) -> bool + Copy,
) where
    T: Copy
        + Debug
        + Add<Output = T>
        + Sub<Output = T>
        + Mul<Output = T>
        + Div<Output = T>
        + Rem<Output = T>
        + BitAnd<Output = T>
        + BitOr<Output = T>
        + BitXor<Output = T>
        + Add<R, Output = T>
        + Sub<R, Output = T>
        + Mul<R, Output = T>
        + Div<R, Output = T>
        + Rem<R, Output = T>
        + BitAnd<R, Output = T>
        + BitOr<R, Output = T>
        + BitXor<R, Output = T>
        + Shl<u32, Output = T>
        + Shr<u32, Output = T>,
    R: Copy + Debug,
{
    additive(values, valid);
    multiplicative(values, valid);
    pairs(values, values, |lhs, rhs| lhs % rhs, valid);
    pairs(values, values, |lhs, rhs| lhs & rhs, valid);
    pairs(values, values, |lhs, rhs| lhs | rhs, valid);
    pairs(values, values, |lhs, rhs| lhs ^ rhs, valid);
    pairs(values, raws, |lhs, rhs| lhs + rhs, valid);
    pairs(values, raws, |lhs, rhs| lhs - rhs, valid);
    pairs(values, raws, |lhs, rhs| lhs * rhs, valid);
    pairs(values, raws, |lhs, rhs| lhs / rhs, valid);
    pairs(values, raws, |lhs, rhs| lhs % rhs, valid);
    pairs(values, raws, |lhs, rhs| lhs & rhs, valid);
    pairs(values, raws, |lhs, rhs| lhs | rhs, valid);
    pairs(values, raws, |lhs, rhs| lhs ^ rhs, valid);
    pairs(values, &amounts(), |lhs, rhs| lhs << rhs, valid);
    pairs(values, &amounts(), |lhs, rhs| lhs >> rhs, valid);
}
"#,
};

/// The negative control: an operand outside the domain, which a proof
/// assumes it never sees, makes `proven`'s `debug_assert!` fail the sweep,
/// and `+` wraps.
pub(crate) const SWEEP_CONTROL: Case = Case {
    name: "sweep_control",
    source: r#"
use crate::sweep::*;

#[typekin::integral(domain = 0..=100)]
pub struct Low(u8);

#[test]
#[should_panic(expected = "typekin closure proof violated")]
fn an_invalid_operand_fails_the_sweep() {
    // SAFETY: `Low` holds a `u8`; 200 is outside its domain, which is what
    // the control needs, and without the `unsafe` overlay nothing assumes the
    // domain.
    let outside = unsafe { ::core::mem::transmute::<u8, Low>(200) };
    pairs(&[outside], &[outside], |lhs, rhs| lhs & rhs, |_| true);
}

#[test]
fn overflow_wraps() {
    let max = ::core::hint::black_box(u8::MAX);
    assert_eq!(max + 1, 0);
}
"#,
};

pub(crate) const SWEEP_INT: Case = Case {
    name: "sweep_int",
    source: r#"
use crate::sweep::*;

#[typekin::integral(domain = 0..=100)]
pub struct Low(u8);

#[typekin::integral(domain = 1..=15 | 200..)]
pub struct Split(u8);

#[typekin::integral(domain = !{7})]
pub struct Holed(u8);

#[typekin::integral(domain = -50..=50)]
pub struct Centered(i8);

#[typekin::integral(domain = ..=-1)]
pub struct Negative(i8);

#[typekin::integral(domain = -10..=10 & !{0})]
pub struct Signed(i8);

#[test]
fn low() {
    let values = members(Low::try_make, u8::MIN..=u8::MAX);
    let raws = (u8::MIN..=u8::MAX).collect::<Vec<_>>();
    every_operator(&values, &raws, |it| Low::try_make(it.raw()).is_ok());
}

#[test]
fn split() {
    let values = members(Split::try_make, u8::MIN..=u8::MAX);
    let raws = (u8::MIN..=u8::MAX).collect::<Vec<_>>();
    every_operator(&values, &raws, |it| Split::try_make(it.raw()).is_ok());
}

#[test]
fn holed() {
    let values = members(Holed::try_make, u8::MIN..=u8::MAX);
    let raws = (u8::MIN..=u8::MAX).collect::<Vec<_>>();
    every_operator(&values, &raws, |it| Holed::try_make(it.raw()).is_ok());
}

#[test]
fn centered() {
    let values = members(Centered::try_make, i8::MIN..=i8::MAX);
    let raws = (i8::MIN..=i8::MAX).collect::<Vec<_>>();
    let valid = |it: &Centered| Centered::try_make(it.raw()).is_ok();
    every_operator(&values, &raws, valid);
    negation(&values, valid);
    each(&values, Centered::abs, valid);
}

#[test]
fn negative() {
    let values = members(Negative::try_make, i8::MIN..=i8::MAX);
    let raws = (i8::MIN..=i8::MAX).collect::<Vec<_>>();
    let valid = |it: &Negative| Negative::try_make(it.raw()).is_ok();
    every_operator(&values, &raws, valid);
    negation(&values, valid);
    each(&values, Negative::abs, valid);
}

#[test]
fn signed() {
    let values = members(Signed::try_make, i8::MIN..=i8::MAX);
    let raws = (i8::MIN..=i8::MAX).collect::<Vec<_>>();
    let valid = |it: &Signed| Signed::try_make(it.raw()).is_ok();
    every_operator(&values, &raws, valid);
    negation(&values, valid);
    each(&values, Signed::abs, valid);
}

#[typekin::integral(domain = mul(4))]
pub struct Fourfold(u8);

#[typekin::integral(domain = mul(3))]
pub struct Triple(u8);

#[typekin::integral(domain = mul(2))]
pub struct Even(i8);

#[test]
fn fourfold() {
    let values = members(Fourfold::try_make, u8::MIN..=u8::MAX);
    let raws = (u8::MIN..=u8::MAX).collect::<Vec<_>>();
    every_operator(&values, &raws, |it| Fourfold::try_make(it.raw()).is_ok());
}

#[test]
fn triple() {
    let values = members(Triple::try_make, u8::MIN..=u8::MAX);
    let raws = (u8::MIN..=u8::MAX).collect::<Vec<_>>();
    every_operator(&values, &raws, |it| Triple::try_make(it.raw()).is_ok());
}

#[test]
fn even() {
    let values = members(Even::try_make, i8::MIN..=i8::MAX);
    let raws = (i8::MIN..=i8::MAX).collect::<Vec<_>>();
    let valid = |it: &Even| Even::try_make(it.raw()).is_ok();
    every_operator(&values, &raws, valid);
    negation(&values, valid);
    each(&values, Even::abs, valid);
}
"#,
};

/// Domains with your own functions, whose operations the compiler decides.
pub(crate) const SWEEP_FUNCTIONS: Case = Case {
    name: "sweep_functions",
    source: r#"
use crate::sweep::*;

const fn is_even(raw: u8) -> bool {
    return raw % 2 == 0;
}

const fn is_odd(raw: i8) -> bool {
    return raw % 2 != 0;
}

const fn is_small(raw: i8) -> bool {
    return -50 <= raw && raw <= 50;
}

#[typekin::integral(domain = self::is_even(_))]
pub struct Even(u8);

#[typekin::wrapping(domain = self::is_even(_))]
pub struct WrappingEven(u8);

#[typekin::integral(domain = self::is_odd(_))]
pub struct Odd(i8);

#[typekin::integral(domain = self::is_small(_))]
pub struct Small(i8);

#[test]
fn even() {
    let values = members(Even::try_make, u8::MIN..=u8::MAX);
    let raws = (u8::MIN..=u8::MAX).collect::<Vec<_>>();
    every_operator(&values, &raws, |it| Even::try_make(it.raw()).is_ok());
}

#[test]
fn wrapping_even() {
    let values = members(WrappingEven::try_make, u8::MIN..=u8::MAX);
    let raws = (u8::MIN..=u8::MAX).collect::<Vec<_>>();
    let valid = |it: &WrappingEven| WrappingEven::try_make(it.raw()).is_ok();
    every_operator(&values, &raws, valid);
}

#[test]
fn odd() {
    let values = members(Odd::try_make, i8::MIN..=i8::MAX);
    let raws = (i8::MIN..=i8::MAX).collect::<Vec<_>>();
    let valid = |it: &Odd| Odd::try_make(it.raw()).is_ok();
    every_operator(&values, &raws, valid);
    negation(&values, valid);
    each(&values, Odd::abs, valid);
}

#[test]
fn small() {
    let values = members(Small::try_make, i8::MIN..=i8::MAX);
    let raws = (i8::MIN..=i8::MAX).collect::<Vec<_>>();
    let valid = |it: &Small| Small::try_make(it.raw()).is_ok();
    every_operator(&values, &raws, valid);
    negation(&values, valid);
    each(&values, Small::abs, valid);
}
"#,
};

pub(crate) const SWEEP_WRAPPING: Case = Case {
    name: "sweep_wrapping",
    source: r#"
use crate::sweep::*;

#[typekin::wrapping(domain = 0..=100)]
pub struct Low(u8);

#[typekin::wrapping(domain = 1..=15 | 200..)]
pub struct Split(u8);

#[typekin::wrapping(domain = !{7})]
pub struct Holed(u8);

#[typekin::wrapping(domain = -50..=50)]
pub struct Centered(i8);

#[typekin::wrapping(domain = ..=-1)]
pub struct Negative(i8);

#[typekin::wrapping(domain = -10..=10 & !{0})]
pub struct Signed(i8);

#[test]
fn low() {
    let values = members(Low::try_make, u8::MIN..=u8::MAX);
    let raws = (u8::MIN..=u8::MAX).collect::<Vec<_>>();
    every_operator(&values, &raws, |it| Low::try_make(it.raw()).is_ok());
}

#[test]
fn split() {
    let values = members(Split::try_make, u8::MIN..=u8::MAX);
    let raws = (u8::MIN..=u8::MAX).collect::<Vec<_>>();
    every_operator(&values, &raws, |it| Split::try_make(it.raw()).is_ok());
}

#[test]
fn holed() {
    let values = members(Holed::try_make, u8::MIN..=u8::MAX);
    let raws = (u8::MIN..=u8::MAX).collect::<Vec<_>>();
    every_operator(&values, &raws, |it| Holed::try_make(it.raw()).is_ok());
}

#[test]
fn centered() {
    let values = members(Centered::try_make, i8::MIN..=i8::MAX);
    let raws = (i8::MIN..=i8::MAX).collect::<Vec<_>>();
    let valid = |it: &Centered| Centered::try_make(it.raw()).is_ok();
    every_operator(&values, &raws, valid);
    negation(&values, valid);
}

#[test]
fn negative() {
    let values = members(Negative::try_make, i8::MIN..=i8::MAX);
    let raws = (i8::MIN..=i8::MAX).collect::<Vec<_>>();
    let valid = |it: &Negative| Negative::try_make(it.raw()).is_ok();
    every_operator(&values, &raws, valid);
    negation(&values, valid);
}

#[test]
fn signed() {
    let values = members(Signed::try_make, i8::MIN..=i8::MAX);
    let raws = (i8::MIN..=i8::MAX).collect::<Vec<_>>();
    let valid = |it: &Signed| Signed::try_make(it.raw()).is_ok();
    every_operator(&values, &raws, valid);
    negation(&values, valid);
}

#[typekin::wrapping(domain = mul(4))]
pub struct Fourfold(u8);

#[typekin::wrapping(domain = mul(3))]
pub struct Triple(u8);

#[typekin::wrapping(domain = mul(2))]
pub struct Even(i8);

#[test]
fn fourfold() {
    let values = members(Fourfold::try_make, u8::MIN..=u8::MAX);
    let raws = (u8::MIN..=u8::MAX).collect::<Vec<_>>();
    every_operator(&values, &raws, |it| Fourfold::try_make(it.raw()).is_ok());
}

#[test]
fn triple() {
    let values = members(Triple::try_make, u8::MIN..=u8::MAX);
    let raws = (u8::MIN..=u8::MAX).collect::<Vec<_>>();
    every_operator(&values, &raws, |it| Triple::try_make(it.raw()).is_ok());
}

#[test]
fn even() {
    let values = members(Even::try_make, i8::MIN..=i8::MAX);
    let raws = (i8::MIN..=i8::MAX).collect::<Vec<_>>();
    let valid = |it: &Even| Even::try_make(it.raw()).is_ok();
    every_operator(&values, &raws, valid);
    negation(&values, valid);
}
"#,
};

pub(crate) const SWEEP_SEQUENTIAL: Case = Case {
    name: "sweep_sequential",
    source: r#"
use crate::sweep::*;

#[typekin::sequential(domain = 0..=100)]
pub struct Low(u8);

#[typekin::sequential(domain = 1..=15 | 200..)]
pub struct Split(u8);

#[typekin::sequential(domain = !{7})]
pub struct Holed(u8);

#[typekin::sequential(domain = -50..=50)]
pub struct Centered(i8);

#[typekin::sequential(domain = ..=-1)]
pub struct Negative(i8);

#[typekin::sequential(domain = -10..=10 & !{0})]
pub struct Signed(i8);

#[test]
fn low() {
    let values = members(Low::try_make, u8::MIN..=u8::MAX);
    additive(&values, |it| Low::try_make(it.raw()).is_ok());
}

#[test]
fn split() {
    let values = members(Split::try_make, u8::MIN..=u8::MAX);
    additive(&values, |it| Split::try_make(it.raw()).is_ok());
}

#[test]
fn holed() {
    let values = members(Holed::try_make, u8::MIN..=u8::MAX);
    additive(&values, |it| Holed::try_make(it.raw()).is_ok());
}

#[test]
fn centered() {
    let values = members(Centered::try_make, i8::MIN..=i8::MAX);
    let valid = |it: &Centered| Centered::try_make(it.raw()).is_ok();
    additive(&values, valid);
    negation(&values, valid);
}

#[test]
fn negative() {
    let values = members(Negative::try_make, i8::MIN..=i8::MAX);
    let valid = |it: &Negative| Negative::try_make(it.raw()).is_ok();
    additive(&values, valid);
    negation(&values, valid);
}

#[test]
fn signed() {
    let values = members(Signed::try_make, i8::MIN..=i8::MAX);
    let valid = |it: &Signed| Signed::try_make(it.raw()).is_ok();
    additive(&values, valid);
    negation(&values, valid);
}

#[typekin::sequential(domain = mul(4))]
pub struct Fourfold(u8);

#[typekin::sequential(domain = mul(3))]
pub struct Triple(u8);

#[typekin::sequential(domain = mul(2))]
pub struct Even(i8);

#[test]
fn fourfold() {
    let values = members(Fourfold::try_make, u8::MIN..=u8::MAX);
    additive(&values, |it| Fourfold::try_make(it.raw()).is_ok());
}

#[test]
fn triple() {
    let values = members(Triple::try_make, u8::MIN..=u8::MAX);
    additive(&values, |it| Triple::try_make(it.raw()).is_ok());
}

#[test]
fn even() {
    let values = members(Even::try_make, i8::MIN..=i8::MAX);
    let valid = |it: &Even| Even::try_make(it.raw()).is_ok();
    additive(&values, valid);
    negation(&values, valid);
}
"#,
};

pub(crate) const SWEEP_CIRCULAR: Case = Case {
    name: "sweep_circular",
    source: r#"
use crate::sweep::*;

#[typekin::circular(domain = 0..=100)]
pub struct Low(u8);

#[typekin::circular(domain = 1..=15 | 200..)]
pub struct Split(u8);

#[typekin::circular(domain = !{7})]
pub struct Holed(u8);

#[typekin::circular(domain = -50..=50)]
pub struct Centered(i8);

#[typekin::circular(domain = ..=-1)]
pub struct Negative(i8);

#[typekin::circular(domain = -10..=10 & !{0})]
pub struct Signed(i8);

#[test]
fn low() {
    let values = members(Low::try_make, u8::MIN..=u8::MAX);
    additive(&values, |it| Low::try_make(it.raw()).is_ok());
}

#[test]
fn split() {
    let values = members(Split::try_make, u8::MIN..=u8::MAX);
    additive(&values, |it| Split::try_make(it.raw()).is_ok());
}

#[test]
fn holed() {
    let values = members(Holed::try_make, u8::MIN..=u8::MAX);
    additive(&values, |it| Holed::try_make(it.raw()).is_ok());
}

#[test]
fn centered() {
    let values = members(Centered::try_make, i8::MIN..=i8::MAX);
    let valid = |it: &Centered| Centered::try_make(it.raw()).is_ok();
    additive(&values, valid);
    negation(&values, valid);
}

#[test]
fn negative() {
    let values = members(Negative::try_make, i8::MIN..=i8::MAX);
    let valid = |it: &Negative| Negative::try_make(it.raw()).is_ok();
    additive(&values, valid);
    negation(&values, valid);
}

#[test]
fn signed() {
    let values = members(Signed::try_make, i8::MIN..=i8::MAX);
    let valid = |it: &Signed| Signed::try_make(it.raw()).is_ok();
    additive(&values, valid);
    negation(&values, valid);
}

#[typekin::circular(domain = mul(4))]
pub struct Fourfold(u8);

#[typekin::circular(domain = mul(3))]
pub struct Triple(u8);

#[typekin::circular(domain = mul(2))]
pub struct Even(i8);

#[test]
fn fourfold() {
    let values = members(Fourfold::try_make, u8::MIN..=u8::MAX);
    additive(&values, |it| Fourfold::try_make(it.raw()).is_ok());
}

#[test]
fn triple() {
    let values = members(Triple::try_make, u8::MIN..=u8::MAX);
    additive(&values, |it| Triple::try_make(it.raw()).is_ok());
}

#[test]
fn even() {
    let values = members(Even::try_make, i8::MIN..=i8::MAX);
    let valid = |it: &Even| Even::try_make(it.raw()).is_ok();
    additive(&values, valid);
    negation(&values, valid);
}
"#,
};

pub(crate) const SWEEP_DELTA: Case = Case {
    name: "sweep_delta",
    source: r#"
use crate::sweep::*;

#[typekin::delta(domain = 0..=100)]
pub struct Low(u8);

#[typekin::delta(domain = 1..=15 | 200..)]
pub struct Split(u8);

#[typekin::delta(domain = !{7})]
pub struct Holed(u8);

#[typekin::delta(domain = -50..=50)]
pub struct Centered(i8);

#[typekin::delta(domain = ..=-1)]
pub struct Negative(i8);

#[typekin::delta(domain = -10..=10 & !{0})]
pub struct Signed(i8);

#[test]
fn low() {
    let values = members(Low::try_make, u8::MIN..=u8::MAX);
    additive(&values, |it| Low::try_make(it.raw()).is_ok());
}

#[test]
fn split() {
    let values = members(Split::try_make, u8::MIN..=u8::MAX);
    additive(&values, |it| Split::try_make(it.raw()).is_ok());
}

#[test]
fn holed() {
    let values = members(Holed::try_make, u8::MIN..=u8::MAX);
    additive(&values, |it| Holed::try_make(it.raw()).is_ok());
}

#[test]
fn centered() {
    let values = members(Centered::try_make, i8::MIN..=i8::MAX);
    let valid = |it: &Centered| Centered::try_make(it.raw()).is_ok();
    additive(&values, valid);
    negation(&values, valid);
}

#[test]
fn negative() {
    let values = members(Negative::try_make, i8::MIN..=i8::MAX);
    let valid = |it: &Negative| Negative::try_make(it.raw()).is_ok();
    additive(&values, valid);
    negation(&values, valid);
}

#[test]
fn signed() {
    let values = members(Signed::try_make, i8::MIN..=i8::MAX);
    let valid = |it: &Signed| Signed::try_make(it.raw()).is_ok();
    additive(&values, valid);
    negation(&values, valid);
}

#[typekin::delta(domain = mul(4))]
pub struct Fourfold(u8);

#[typekin::delta(domain = mul(3))]
pub struct Triple(u8);

#[typekin::delta(domain = mul(2))]
pub struct Even(i8);

#[test]
fn fourfold() {
    let values = members(Fourfold::try_make, u8::MIN..=u8::MAX);
    additive(&values, |it| Fourfold::try_make(it.raw()).is_ok());
}

#[test]
fn triple() {
    let values = members(Triple::try_make, u8::MIN..=u8::MAX);
    additive(&values, |it| Triple::try_make(it.raw()).is_ok());
}

#[test]
fn even() {
    let values = members(Even::try_make, i8::MIN..=i8::MAX);
    let valid = |it: &Even| Even::try_make(it.raw()).is_ok();
    additive(&values, valid);
    negation(&values, valid);
}
"#,
};

/// `saturating` takes one interval at every width.
pub(crate) const SWEEP_SATURATING: Case = Case {
    name: "sweep_saturating",
    source: r#"
use crate::sweep::*;

#[typekin::saturating(domain = 0..=100)]
pub struct Low(u8);

#[typekin::saturating(domain = 5..=250)]
pub struct Inner(u8);

#[typekin::saturating(domain = -50..=50)]
pub struct Centered(i8);

#[typekin::saturating(domain = ..=-1)]
pub struct Negative(i8);

#[test]
fn low() {
    let values = members(Low::try_make, u8::MIN..=u8::MAX);
    let valid = |it: &Low| Low::try_make(it.raw()).is_ok();
    additive(&values, valid);
    multiplicative(&values, valid);
}

#[test]
fn inner() {
    let values = members(Inner::try_make, u8::MIN..=u8::MAX);
    let valid = |it: &Inner| Inner::try_make(it.raw()).is_ok();
    additive(&values, valid);
    multiplicative(&values, valid);
}

#[test]
fn centered() {
    let values = members(Centered::try_make, i8::MIN..=i8::MAX);
    let valid = |it: &Centered| Centered::try_make(it.raw()).is_ok();
    additive(&values, valid);
    multiplicative(&values, valid);
    negation(&values, valid);
}

#[test]
fn negative() {
    let values = members(Negative::try_make, i8::MIN..=i8::MAX);
    let valid = |it: &Negative| Negative::try_make(it.raw()).is_ok();
    additive(&values, valid);
    multiplicative(&values, valid);
    negation(&values, valid);
}
"#,
};
