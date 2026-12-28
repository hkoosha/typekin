//! The closure prover, verified once in typekin's own tests (ADR 0005): the
//! interval analysis (`int_closure::analyze`) against an independent reference
//! evaluator, on every domain of one and two intervals of 4- to 6-bit types
//! and on sampled domains of 64- and 128-bit ones, and the facts the
//! `unsafe` forms assume: `fits_in` (U3), the domain's intervals and hull
//! (U1), and the zero probe (U2). The reference computes with Rust's own
//! `i128` and `u128` arithmetic, never typekin's `Int`, and is pinned to
//! `u8` and `i8` value by value and to `eval`. Loops over generated tables
//! of cases are deliberate here.

/// The reference evaluator, the operations the prover decides, the domain
/// generators, and the verification of one verdict.
#[cfg(test)]
mod machinery {
    use std::sync::OnceLock;
    use std::sync::atomic::{
        AtomicUsize,
        Ordering,
    };

    use typekin_proof::internal::closure::{
        IntOp,
        Operand,
        OverflowPolicy,
    };

    use crate::domain::int_closure::{
        Closure,
        analyze,
    };
    use crate::domain::int_form::{
        Form,
        Piece,
        first_member,
    };
    use crate::zmachinery::values::{
        Int,
        IntTy,
        IntervalSet,
        Width,
    };

    pub(crate) const POLICIES: [OverflowPolicy; 3] = [
        OverflowPolicy::Checked,
        OverflowPolicy::Wrapping,
        OverflowPolicy::Saturating,
    ];

    pub(crate) const BINARY: [IntOp; 11] = [
        IntOp::Add,
        IntOp::Sub,
        IntOp::Mul,
        IntOp::Div,
        IntOp::Rem,
        IntOp::DivEuclid,
        IntOp::RemEuclid,
        IntOp::BitAnd,
        IntOp::BitOr,
        IntOp::BitXor,
        IntOp::Midpoint,
    ];

    pub(crate) const SHIFTS: [IntOp; 4] = [
        IntOp::Shr,
        IntOp::UnboundedShr,
        IntOp::Shl,
        IntOp::UnboundedShl,
    ];

    pub(crate) const UNARY: [IntOp; 4] = [
        IntOp::Neg,
        IntOp::Not,
        IntOp::Abs,
        IntOp::Isqrt,
    ];

    /// Every operation, right-hand side, and policy the prover decides.
    pub(crate) fn combos() -> Vec<(IntOp, Operand, OverflowPolicy)> {
        let mut result = Vec::new();
        for policy in POLICIES {
            for op in BINARY {
                result.push((op, Operand::Valid, policy));
                result.push((op, Operand::Every, policy));
            }
            for op in SHIFTS {
                result.push((op, Operand::ShiftAmount, policy));
                result.push((op, Operand::Valid, policy));
                result.push((op, Operand::Every, policy));
            }
            for op in UNARY {
                result.push((op, Operand::Unary, policy));
            }
        }
        return result;
    }

    // -------------------------------------------------------------------------
    // The reference evaluator

    /// A mathematical result: a value, or beyond every `Int` in one
    /// direction.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(crate) enum Exact {
        Below,
        Value(Int),
        Above,
    }

    fn divides(op: IntOp) -> bool {
        return matches!(
            op,
            IntOp::Div | IntOp::Rem | IntOp::DivEuclid | IntOp::RemEuclid
        );
    }

    fn mask(bits: u32) -> u128 {
        return match bits {
            128 => u128::MAX,
            _ => (1 << bits) - 1,
        };
    }

    fn in_type(
        ty: IntTy,
        value: Int,
    ) -> bool {
        return ty.min <= value && value <= ty.max;
    }

    /// The value of `ty` whose two's-complement bits are `pattern`'s low
    /// ones.
    pub(crate) fn reduce(
        ty: IntTy,
        pattern: u128,
    ) -> Int {
        return match ty.signed {
            true => wrap_signed(ty.bits, pattern as i128),
            false => Int::NonNegative(pattern & mask(ty.bits)),
        };
    }

    /// `value` reduced modulo `2^bits` into a signed `bits`-bit value.
    fn wrap_signed(
        bits: u32,
        value: i128,
    ) -> Int {
        if bits == 128 {
            return Int::from_i128(value);
        }
        let modulus = 1i128 << bits;
        let reduced = value.rem_euclid(modulus);
        return match reduced >= modulus / 2 {
            true => Int::from_i128(reduced - modulus),
            false => Int::from_i128(reduced),
        };
    }

    /// The mathematical result of a non-shift operation on operands of
    /// `ty`; `None` where it has no value (a zero divisor, `isqrt` of a
    /// negative).
    pub(crate) fn exact(
        op: IntOp,
        ty: IntTy,
        lhs: Int,
        rhs: Option<Int>,
    ) -> Option<Exact> {
        return match ty.signed {
            true => signed_exact(op, lhs.to_i128(), rhs.map(Int::to_i128)),
            false => {
                unsigned_exact(op, ty, lhs.magnitude(), rhs.map(Int::magnitude))
            }
        };
    }

    fn signed_exact(
        op: IntOp,
        a: i128,
        b: Option<i128>,
    ) -> Option<Exact> {
        let b = || b.expect("a binary operation has a right-hand operand");
        let value = |it: i128| Some(Exact::Value(Int::from_i128(it)));
        let beyond = |above: bool| match above {
            true => Some(Exact::Above),
            false => Some(Exact::Below),
        };
        if divides(op) && b() == 0 {
            return None;
        }
        return match op {
            IntOp::Add => {
                a.checked_add(b()).map_or_else(|| beyond(a > 0), value)
            }
            IntOp::Sub => {
                a.checked_sub(b()).map_or_else(|| beyond(a >= 0), value)
            }
            IntOp::Mul => a
                .checked_mul(b())
                .map_or_else(|| beyond((a < 0) == (b() < 0)), value),
            IntOp::Div => {
                a.checked_div(b()).map_or_else(|| beyond(true), value)
            }
            IntOp::DivEuclid => a
                .checked_div_euclid(b())
                .map_or_else(|| beyond(true), value),
            // Only `i128::MIN % -1` has no `i128` result, and it is 0.
            IntOp::Rem => value(a.checked_rem(b()).unwrap_or(0)),
            IntOp::RemEuclid => value(a.checked_rem_euclid(b()).unwrap_or(0)),
            IntOp::BitAnd => value(a & b()),
            IntOp::BitOr => value(a | b()),
            IntOp::BitXor => value(a ^ b()),
            IntOp::Midpoint => value(a.midpoint(b())),
            IntOp::Isqrt => a.checked_isqrt().and_then(value),
            IntOp::Neg => a.checked_neg().map_or_else(|| beyond(true), value),
            IntOp::Not => value(!a),
            IntOp::Abs => a.checked_abs().map_or_else(|| beyond(true), value),
            IntOp::Shr
            | IntOp::UnboundedShr
            | IntOp::Shl
            | IntOp::UnboundedShl => {
                unreachable!("shifts are evaluated by `shift`")
            }
        };
    }

    fn unsigned_exact(
        op: IntOp,
        ty: IntTy,
        a: u128,
        b: Option<u128>,
    ) -> Option<Exact> {
        let b = || b.expect("a binary operation has a right-hand operand");
        let value = |it: u128| Some(Exact::Value(Int::NonNegative(it)));
        if divides(op) && b() == 0 {
            return None;
        }
        return match op {
            IntOp::Add => a.checked_add(b()).map_or(Some(Exact::Above), value),
            IntOp::Sub => a.checked_sub(b()).map_or(Some(Exact::Below), value),
            IntOp::Mul => a.checked_mul(b()).map_or(Some(Exact::Above), value),
            IntOp::Div | IntOp::DivEuclid => value(a / b()),
            IntOp::Rem | IntOp::RemEuclid => value(a % b()),
            IntOp::BitAnd => value(a & b()),
            IntOp::BitOr => value(a | b()),
            IntOp::BitXor => value(a ^ b()),
            IntOp::Midpoint => value(a.midpoint(b())),
            IntOp::Isqrt => value(a.isqrt()),
            IntOp::Neg => match a {
                0 => value(0),
                _ => Some(Exact::Below),
            },
            IntOp::Not => value(!a & mask(ty.bits)),
            IntOp::Abs => value(a),
            IntOp::Shr
            | IntOp::UnboundedShr
            | IntOp::Shl
            | IntOp::UnboundedShl => {
                unreachable!("shifts are evaluated by `shift`")
            }
        };
    }

    /// The wrapping result of an operation that may overflow, from Rust's
    /// own wrapping arithmetic reduced to `ty`; the exact value otherwise.
    fn wrapped(
        op: IntOp,
        ty: IntTy,
        lhs: Int,
        rhs: Option<Int>,
        exact: Exact,
    ) -> Int {
        if ty.signed {
            let (a, b) = (lhs.to_i128(), rhs.map(Int::to_i128));
            let b = || b.expect("a binary operation has a right-hand operand");
            let raw = match op {
                IntOp::Add => a.wrapping_add(b()),
                IntOp::Sub => a.wrapping_sub(b()),
                IntOp::Mul => a.wrapping_mul(b()),
                IntOp::Div => a.wrapping_div(b()),
                IntOp::DivEuclid => a.wrapping_div_euclid(b()),
                IntOp::Rem => a.wrapping_rem(b()),
                IntOp::RemEuclid => a.wrapping_rem_euclid(b()),
                IntOp::Neg => a.wrapping_neg(),
                IntOp::Abs => a.wrapping_abs(),
                _ => return value_of(exact),
            };
            return wrap_signed(ty.bits, raw);
        }
        let (a, b) = (lhs.magnitude(), rhs.map(Int::magnitude));
        let b = || b.expect("a binary operation has a right-hand operand");
        let raw = match op {
            IntOp::Add => a.wrapping_add(b()),
            IntOp::Sub => a.wrapping_sub(b()),
            IntOp::Mul => a.wrapping_mul(b()),
            IntOp::Neg => a.wrapping_neg(),
            _ => return value_of(exact),
        };
        return Int::NonNegative(raw & mask(ty.bits));
    }

    fn value_of(exact: Exact) -> Int {
        let Exact::Value(it) = exact
        else {
            unreachable!("only overflowing operations leave the type");
        };
        return it;
    }

    /// A shift by `amount`: `Shr` and `Shl` mask under `Wrapping` (the
    /// amount modulo the width) and have no value past the width otherwise;
    /// `UnboundedShr` and `UnboundedShl` shift every amount past the width
    /// (negative ones included) by the width. A left shift drops the bits
    /// past the width.
    fn shift(
        op: IntOp,
        policy: OverflowPolicy,
        ty: IntTy,
        lhs: Int,
        amount: Int,
    ) -> Option<Int> {
        let bits = ty.bits as u128;
        let in_range = !amount.is_negative() && amount.magnitude() < bits;
        let unbounded = matches!(op, IntOp::UnboundedShr | IntOp::UnboundedShl);
        let by = match (unbounded, policy) {
            (false, OverflowPolicy::Wrapping) => {
                let rest = amount.magnitude() % bits;
                match amount.is_negative() && rest != 0 {
                    true => bits - rest,
                    false => rest,
                }
            }
            (false, _) if !in_range => return None,
            (true, _) if !in_range => bits,
            _ => amount.magnitude(),
        };
        if matches!(op, IntOp::Shl | IntOp::UnboundedShl) {
            return Some(match by >= 128 {
                true => Int::NonNegative(0),
                false => reduce(ty, lhs.pattern() << by),
            });
        }
        if ty.signed {
            let a = lhs.to_i128();
            return Some(Int::from_i128(match by >= 128 {
                true => a >> 127,
                false => a >> by,
            }));
        }
        let a = lhs.magnitude();
        return Some(Int::NonNegative(match by >= 128 {
            true => 0,
            false => a >> by,
        }));
    }

    /// What `op` under `policy` yields on operands of `ty`: `None` where it
    /// yields no value (a panic or `None` in Rust). `rhs` is the amount of
    /// a shift and `None` for unary operations.
    pub(crate) fn reference(
        op: IntOp,
        policy: OverflowPolicy,
        ty: IntTy,
        lhs: Int,
        rhs: Option<Int>,
    ) -> Option<Int> {
        if SHIFTS.contains(&op) {
            let amount = rhs.expect("a shift has an amount");
            return shift(op, policy, ty, lhs, amount);
        }
        let exact = exact(op, ty, lhs, rhs)?;
        // Rust's `checked_rem` and `checked_rem_euclid` refuse `MIN % -1`.
        if policy == OverflowPolicy::Checked
            && matches!(op, IntOp::Rem | IntOp::RemEuclid)
            && ty.signed
            && lhs == ty.min
            && rhs == Some(Int::Negative(1))
        {
            return None;
        }
        return match policy {
            OverflowPolicy::Checked => match exact {
                Exact::Value(it) if in_type(ty, it) => Some(it),
                _ => None,
            },
            OverflowPolicy::Saturating => Some(match exact {
                Exact::Below => ty.min,
                Exact::Above => ty.max,
                Exact::Value(it) => it.clamp(ty.min, ty.max),
            }),
            OverflowPolicy::Wrapping => Some(wrapped(op, ty, lhs, rhs, exact)),
        };
    }

    // -------------------------------------------------------------------------
    // Values and domains

    /// Values near the bounds, zero, and the powers of two of `ty`.
    pub(crate) fn edges(ty: IntTy) -> Vec<Int> {
        let mut result = Vec::new();
        let mut push = |it: Option<Int>| {
            if let Some(it) = it.filter(|it| ty.min <= *it && *it <= ty.max) {
                result.push(it);
            }
        };
        for base in [
            ty.min,
            ty.max,
            Int::NonNegative(0),
        ] {
            push(Some(base));
            push(base.successor());
            push(base.predecessor());
        }
        for power in 0..ty.bits {
            for value in [
                Int::NonNegative(1 << power),
                Int::Negative(1 << power),
            ] {
                push(Some(value));
                push(value.successor());
                push(value.predecessor());
            }
        }
        result.sort();
        result.dedup();
        return result;
    }

    /// Every value of a type of at most 16 bits.
    pub(crate) fn values(ty: IntTy) -> Vec<Int> {
        assert!(ty.bits <= 16, "{} bits are too many to enumerate", ty.bits);
        return (ty.min.to_i128()..=ty.max.to_i128())
            .map(Int::from_i128)
            .collect();
    }

    /// Every interval of `ty`, the full range included.
    pub(crate) fn intervals(ty: IntTy) -> Vec<Vec<(Int, Int)>> {
        let values = values(ty);
        let mut result = Vec::new();
        for (index, lo) in values.iter().enumerate() {
            for hi in &values[index..] {
                result.push(vec![(*lo, *hi)]);
            }
        }
        return result;
    }

    /// Every union of two intervals of `ty` with a gap between them.
    pub(crate) fn unions(ty: IntTy) -> Vec<Vec<(Int, Int)>> {
        let values = values(ty);
        let mut result = Vec::new();
        for a in 0..values.len() {
            for b in a..values.len() {
                for c in b + 2..values.len() {
                    for d in c..values.len() {
                        result.push(vec![
                            (values[a], values[b]),
                            (values[c], values[d]),
                        ]);
                    }
                }
            }
        }
        return result;
    }

    /// The moduli of the class generators: powers of two, which survive
    /// wrapping, and others, which do not.
    pub(crate) const MODULI: [u128; 5] = [
        2,
        3,
        4,
        5,
        8,
    ];

    /// The members of `residue`'s class modulo `modulus` in `ty`.
    fn class_members(
        ty: IntTy,
        modulus: u128,
        residue: u128,
    ) -> Vec<Int> {
        let step = Int::NonNegative(modulus);
        return values(ty)
            .into_iter()
            .filter(|it| {
                let rest = it.checked_rem_euclid(step).expect("a modulus");
                return rest.magnitude() == residue;
            })
            .collect();
    }

    /// Every range of every class of `modulus` in `ty`.
    fn class_ranges(
        ty: IntTy,
        modulus: u128,
    ) -> Vec<Piece> {
        let mut result = Vec::new();
        for residue in 0..modulus {
            let members = class_members(ty, modulus, residue);
            for (index, lo) in members.iter().enumerate() {
                for hi in &members[index..] {
                    result.push(Piece {
                        residue,
                        lo: *lo,
                        hi: *hi,
                    });
                }
            }
        }
        return result;
    }

    /// Every form of one residue class over a range (`mul(m) & lo..=hi`
    /// shifted), for each of `MODULI`.
    pub(crate) fn classes(ty: IntTy) -> Vec<Form> {
        let mut result = Vec::new();
        for modulus in MODULI {
            for piece in class_ranges(ty, modulus) {
                result.push(Form {
                    modulus,
                    pieces: vec![piece],
                });
            }
        }
        return result;
    }

    /// Every form of two residue classes of the moduli 2, 3, and 4, each
    /// over its own range (`!mul(3)` cut to ranges).
    pub(crate) fn class_unions(ty: IntTy) -> Vec<Form> {
        let mut result = Vec::new();
        for modulus in [
            2,
            3,
            4,
        ] {
            let ranges = class_ranges(ty, modulus);
            for first in &ranges {
                for second in &ranges {
                    if first.residue < second.residue {
                        result.push(Form {
                            modulus,
                            pieces: vec![
                                *first,
                                *second,
                            ],
                        });
                    }
                }
            }
        }
        return result;
    }

    /// Interval domains as forms of modulus 1.
    pub(crate) fn forms(domains: Vec<Vec<(Int, Int)>>) -> Vec<Form> {
        return domains
            .into_iter()
            .map(|it| Form::of_intervals(&IntervalSet::new(it)))
            .collect();
    }

    pub(crate) fn holds(
        domain: &Form,
        value: Int,
    ) -> bool {
        return domain.contains(value);
    }

    /// Every member of a small domain.
    pub(crate) fn members(domain: &Form) -> Vec<Int> {
        let step = domain.modulus as usize;
        let mut result = domain
            .pieces
            .iter()
            .flat_map(|it| (it.lo.to_i128()..=it.hi.to_i128()).step_by(step))
            .map(Int::from_i128)
            .collect::<Vec<_>>();
        result.sort();
        return result;
    }

    /// Every shift amount up to twice the width of `ty`: the semantics repeat
    /// beyond it.
    fn shift_amounts(ty: IntTy) -> Vec<Option<Int>> {
        return (0..=2 * ty.bits as u128 + 1)
            .map(|it| Some(Int::NonNegative(it)))
            .collect();
    }

    /// Every right-hand operand of a small domain of `ty`: the domain's
    /// members, every value of `ty`, every one of `shift_amounts`, or none.
    fn operands(
        ty: IntTy,
        domain: &Form,
        rhs: Operand,
    ) -> Vec<Option<Int>> {
        return match rhs {
            Operand::Valid => members(domain).into_iter().map(Some).collect(),
            Operand::Every => values(ty).into_iter().map(Some).collect(),
            Operand::ShiftAmount => shift_amounts(ty),
            Operand::Unary => vec![None],
        };
    }

    // -------------------------------------------------------------------------
    // Verification

    /// How often each verdict came: a sweep that proves or refutes nothing
    /// has tested nothing.
    #[derive(Debug, Default)]
    pub(crate) struct Tally {
        pub(crate) proven: AtomicUsize,
        pub(crate) refuted: AtomicUsize,
        pub(crate) unknown: AtomicUsize,
    }

    impl Tally {
        pub(crate) fn assert_decisive(&self) {
            let proven = self.proven.load(Ordering::Relaxed);
            let refuted = self.refuted.load(Ordering::Relaxed);
            assert!(proven > 0 && refuted > 0, "{self:?}");
        }
    }

    /// Whether the right-hand operand `rhs` is one the right-hand side
    /// admits.
    pub(crate) fn admits(
        ty: IntTy,
        domain: &Form,
        rhs: Operand,
        operand: Option<Int>,
    ) -> bool {
        return match (rhs, operand) {
            (Operand::Valid, Some(it)) => holds(domain, it),
            (Operand::Every, Some(it)) => in_type(ty, it),
            (Operand::ShiftAmount, Some(it)) => !it.is_negative(),
            (Operand::Unary, None) => true,
            _ => false,
        };
    }

    /// A refutation names valid operands whose result the reference
    /// computes and the domain rejects.
    pub(crate) fn assert_refutation(
        case: &str,
        ty: IntTy,
        domain: &Form,
        (op, rhs, policy): (IntOp, Operand, OverflowPolicy),
        (lhs, operand, result): (Int, Option<Int>, Int),
    ) {
        let produced = reference(op, policy, ty, lhs, operand);

        assert!(holds(domain, lhs), "{case}: {lhs} is valid");
        assert!(
            admits(ty, domain, rhs, operand),
            "{case}: {operand:?} is a valid operand"
        );
        assert_eq!(produced, Some(result), "{case}: {lhs} {op:?} {operand:?}");
        assert!(!holds(domain, result), "{case}: {result} is invalid");
    }

    /// Which operand pairs a proven verdict is checked on: every pair of a
    /// small type, or samples near the ends of a wide one.
    #[derive(Clone, Copy, Debug)]
    pub(crate) enum Operands {
        Every,
        Sampled,
    }

    impl Operands {
        fn lhs(
            self,
            ty: IntTy,
            domain: &Form,
        ) -> Vec<Int> {
            return match self {
                Self::Every => members(domain),
                Self::Sampled => samples(ty, domain),
            };
        }

        fn rhs(
            self,
            ty: IntTy,
            domain: &Form,
            rhs: Operand,
        ) -> Vec<Option<Int>> {
            return match (self, rhs) {
                (Self::Every, _) => operands(ty, domain, rhs),
                (Self::Sampled, Operand::Valid) => {
                    samples(ty, domain).into_iter().map(Some).collect()
                }
                (Self::Sampled, Operand::Every) => {
                    pool(ty).into_iter().map(Some).collect()
                }
                (Self::Sampled, Operand::ShiftAmount) => (0..=ty.bits as u128
                    + 1)
                    .chain([
                        2 * ty.bits as u128,
                        2 * ty.bits as u128 + 1,
                        1000,
                    ])
                    .map(|it| Some(Int::NonNegative(it)))
                    .collect(),
                (Self::Sampled, Operand::Unary) => vec![None],
            };
        }
    }

    /// Each piece's ends, the members next to them, and its quarters, moved
    /// up to the next member of the piece's class.
    pub(crate) fn samples(
        ty: IntTy,
        domain: &Form,
    ) -> Vec<Int> {
        let step = Int::NonNegative(domain.modulus);
        let mut result = Vec::new();
        for Piece { residue, lo, hi } in &domain.pieces {
            let (lo, hi) = (*lo, *hi);
            let span = hi.pattern().wrapping_sub(lo.pattern());
            let mut near = (0..=4)
                .map(|quarter| {
                    let offset = span / 4 * quarter;
                    return reduce(ty, lo.pattern().wrapping_add(offset));
                })
                .collect::<Vec<_>>();
            near.extend(lo.checked_add(step));
            near.extend(hi.checked_sub(step));
            for it in near {
                result.extend(
                    first_member(it, *residue, domain.modulus)
                        .filter(|it| lo <= *it && *it <= hi),
                );
            }
            result.extend([
                lo,
                hi,
            ]);
        }
        result.sort();
        result.dedup();
        return result;
    }

    /// Values of a wide type near its bounds, zero, and the powers of two
    /// that type widths meet.
    pub(crate) fn pool(ty: IntTy) -> Vec<Int> {
        let mut result = Vec::new();
        let mut near = |value: Int| {
            for it in [
                value.predecessor().and_then(Int::predecessor),
                value.predecessor(),
                Some(value),
                value.successor(),
                value.successor().and_then(Int::successor),
            ]
            .into_iter()
            .flatten()
            {
                if in_type(ty, it) {
                    result.push(it);
                }
            }
        };
        for value in [
            ty.min,
            ty.max,
            Int::NonNegative(0),
        ] {
            near(value);
        }
        for power in [
            7,
            8,
            15,
            16,
            31,
            32,
            63,
            64,
            126,
            127,
        ] {
            near(Int::NonNegative(1 << power));
            near(Int::Negative(1 << power));
        }
        result.sort();
        result.dedup();
        return result;
    }

    /// The reference's results of one combination on every operand pair of a
    /// type of at most 8 bits, computed once for all domains of a sweep. A
    /// result is its value's place in `values`, and `None` where there is none.
    pub(crate) struct Table {
        /// How many right-hand operands each left-hand one has.
        width: usize,
        results: Vec<Option<u8>>,
    }

    impl Table {
        fn new(
            (op, rhs, policy): (IntOp, Operand, OverflowPolicy),
            ty: IntTy,
        ) -> Self {
            let right = match rhs {
                Operand::Valid | Operand::Every => {
                    values(ty).into_iter().map(Some).collect()
                }
                Operand::ShiftAmount => shift_amounts(ty),
                Operand::Unary => vec![None],
            };
            let mut results = Vec::new();
            for lhs in values(ty) {
                for operand in &right {
                    let result = reference(op, policy, ty, lhs, *operand);
                    results.push(result.map(|it| {
                        return u8::try_from(place(ty, it))
                            .expect("a value of at most 8 bits");
                    }));
                }
            }
            return Self {
                width: right.len(),
                results,
            };
        }

        /// Whether `domain` holds every result on its members and the
        /// right-hand operands `rhs` admits.
        fn closed(
            &self,
            ty: IntTy,
            domain: &Form,
            rhs: Operand,
        ) -> bool {
            let valid = values(ty)
                .into_iter()
                .map(|it| holds(domain, it))
                .collect::<Vec<_>>();
            let members = members(domain)
                .into_iter()
                .map(|it| place(ty, it))
                .collect::<Vec<_>>();
            let accepted = |result: &Option<u8>| {
                return result.is_none_or(|it| valid[usize::from(it)]);
            };
            return members.iter().all(|lhs| {
                let row = &self.results[lhs * self.width..][..self.width];
                return match rhs {
                    Operand::Valid => {
                        members.iter().all(|it| accepted(&row[*it]))
                    }
                    _ => row.iter().all(accepted),
                };
            });
        }
    }

    /// The place of `value` in `values(ty)`.
    fn place(
        ty: IntTy,
        value: Int,
    ) -> usize {
        let offset = value.to_i128() - ty.min.to_i128();
        return usize::try_from(offset).expect("a value of the type");
    }

    /// A combination's `Table` for each pointer width.
    type Tables = [OnceLock<Table>; Width::COUNT];

    /// The prover's verdict on `domain` at each pointer width (`types`; the
    /// domain lies in the narrowest), with at most `work` operand part
    /// pairs, checked against the reference on `operands`: by `tables` where
    /// those are every pair.
    pub(crate) fn verify(
        types: [IntTy; Width::COUNT],
        domain: &Form,
        combo: (IntOp, Operand, OverflowPolicy),
        (operands, work): (Operands, usize),
        tables: &Tables,
        tally: &Tally,
    ) {
        let (op, rhs, policy) = combo;
        let case = || {
            let bits = types.map(|it| it.bits);
            let signed = types[0].signed;
            return format!(
                "{domain:?} ({bits:?} bits, signed {signed}): {op:?} {rhs:?} \
                {policy:?}"
            );
        };
        match analyze(
            op,
            rhs,
            policy,
            types,
            [domain; 3],
            work,
            &Default::default(),
        ) {
            Closure::Proven => {
                for (index, ty) in types.into_iter().enumerate() {
                    // An equal width repeats the same check.
                    if types[..index].iter().any(|it| it.bits == ty.bits) {
                        continue;
                    }
                    let every = matches!(operands, Operands::Every);
                    if every
                        && tables[index]
                            .get_or_init(|| Table::new(combo, ty))
                            .closed(ty, domain, rhs)
                    {
                        continue;
                    }
                    // Samples, or a failure, whose operands this names.
                    let right = operands.rhs(ty, domain, rhs);
                    for lhs in operands.lhs(ty, domain) {
                        for operand in &right {
                            let operand = *operand;
                            let Some(result) =
                                reference(op, policy, ty, lhs, operand)
                            else {
                                continue;
                            };

                            assert!(
                                holds(domain, result),
                                "{}: {lhs} with {operand:?} gives {result} \
                                at {} bits, proven valid",
                                case(),
                                ty.bits
                            );
                        }
                    }
                    assert!(!every, "{}: only the table fails", case());
                }
                tally.proven.fetch_add(1, Ordering::Relaxed);
            }
            Closure::Refuted {
                lhs,
                rhs: operand,
                result,
                width,
                all_widths,
            } => {
                let at = match all_widths {
                    true => types.to_vec(),
                    false => vec![types[width.index()]],
                };
                for ty in at {
                    let counterexample = (lhs, operand, result);
                    assert_refutation(
                        &case(),
                        ty,
                        domain,
                        combo,
                        counterexample,
                    );
                }
                tally.refuted.fetch_add(1, Ordering::Relaxed);
            }
            Closure::Unknown { .. } => {
                tally.unknown.fetch_add(1, Ordering::Relaxed);
            }
            other => panic!("{}: {other:?}", case()),
        }
    }

    /// Every combination on every domain, spread over the machine's
    /// threads, without widening.
    pub(crate) fn sweep(
        types: [IntTy; Width::COUNT],
        domains: &[Form],
        operands: Operands,
    ) -> Tally {
        return sweep_widened(types, domains, operands, usize::MAX);
    }

    /// `sweep` with at most `work` operand part pairs, so that operands of
    /// more parts are widened (E27).
    pub(crate) fn sweep_widened(
        types: [IntTy; Width::COUNT],
        domains: &[Form],
        operands: Operands,
        work: usize,
    ) -> Tally {
        let combos = combos();
        let tables =
            combos.iter().map(|_| Tables::default()).collect::<Vec<_>>();
        let tally = Tally::default();
        let next = AtomicUsize::new(0);
        let total = combos.len() * domains.len();
        let threads =
            std::thread::available_parallelism().map_or(1, |it| it.get());
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        if index >= total {
                            return;
                        }
                        let (domain, combo) =
                            (index / combos.len(), index % combos.len());
                        verify(
                            types,
                            &domains[domain],
                            combos[combo],
                            (operands, work),
                            &tables[combo],
                            &tally,
                        );
                    }
                });
            }
        });
        return tally;
    }
}

/// The reference against Rust's own `u8` and `i8` operations, value by
/// value, and against `eval` (which `t_domain_int_closure` pins to Rust) at
/// every narrow width and on samples of wide ones.
#[cfg(test)]
mod reference_slow {
    use typekin_proof::internal::closure::{
        IntOp,
        OverflowPolicy,
    };

    use super::machinery::*;
    use crate::domain::int_closure::eval;
    use crate::zmachinery::values::{
        Int,
        IntTy,
    };

    /// Rust's own result for `u8`, where Rust has the operation under the
    /// policy; the shift amount is `rhs as u32`, as a cast in Rust gives.
    fn native_u8(
        op: IntOp,
        policy: OverflowPolicy,
        a: u8,
        rhs: i128,
    ) -> Option<Option<u8>> {
        let (b, amount) = (rhs as u8, rhs as u32);
        let divides = b != 0;
        use IntOp::*;
        use OverflowPolicy::*;
        return Some(match (op, policy) {
            (Add, Checked) => a.checked_add(b),
            (Add, Wrapping) => Some(a.wrapping_add(b)),
            (Add, Saturating) => Some(a.saturating_add(b)),
            (Sub, Checked) => a.checked_sub(b),
            (Sub, Wrapping) => Some(a.wrapping_sub(b)),
            (Sub, Saturating) => Some(a.saturating_sub(b)),
            (Mul, Checked) => a.checked_mul(b),
            (Mul, Wrapping) => Some(a.wrapping_mul(b)),
            (Mul, Saturating) => Some(a.saturating_mul(b)),
            (Div, Checked) => a.checked_div(b),
            (Div, Wrapping) => divides.then(|| a.wrapping_div(b)),
            (Div, Saturating) => divides.then(|| a.saturating_div(b)),
            (Rem, Checked) => a.checked_rem(b),
            (Rem, Wrapping) => divides.then(|| a.wrapping_rem(b)),
            (DivEuclid, Checked) => a.checked_div_euclid(b),
            (DivEuclid, Wrapping) => divides.then(|| a.wrapping_div_euclid(b)),
            (RemEuclid, Checked) => a.checked_rem_euclid(b),
            (RemEuclid, Wrapping) => divides.then(|| a.wrapping_rem_euclid(b)),
            (BitAnd, _) => Some(a & b),
            (BitOr, _) => Some(a | b),
            (BitXor, _) => Some(a ^ b),
            (Midpoint, _) => Some(a.midpoint(b)),
            (Shr, Checked) => a.checked_shr(amount),
            (Shr, Wrapping) => Some(a.wrapping_shr(amount)),
            (UnboundedShr, _) => Some(a.unbounded_shr(amount)),
            (Shl, Checked) => a.checked_shl(amount),
            (Shl, Wrapping) => Some(a.wrapping_shl(amount)),
            (UnboundedShl, _) => Some(a.unbounded_shl(amount)),
            (Neg, Checked) => a.checked_neg(),
            (Neg, Wrapping) => Some(a.wrapping_neg()),
            (Not, _) => Some(!a),
            (Abs, _) => Some(a),
            (Isqrt, _) => Some(a.isqrt()),
            _ => return None,
        });
    }

    /// Rust's own result for `i8`, as `native_u8`.
    fn native_i8(
        op: IntOp,
        policy: OverflowPolicy,
        a: i8,
        rhs: i128,
    ) -> Option<Option<i8>> {
        let (b, amount) = (rhs as i8, rhs as u32);
        let divides = b != 0;
        use IntOp::*;
        use OverflowPolicy::*;
        return Some(match (op, policy) {
            (Add, Checked) => a.checked_add(b),
            (Add, Wrapping) => Some(a.wrapping_add(b)),
            (Add, Saturating) => Some(a.saturating_add(b)),
            (Sub, Checked) => a.checked_sub(b),
            (Sub, Wrapping) => Some(a.wrapping_sub(b)),
            (Sub, Saturating) => Some(a.saturating_sub(b)),
            (Mul, Checked) => a.checked_mul(b),
            (Mul, Wrapping) => Some(a.wrapping_mul(b)),
            (Mul, Saturating) => Some(a.saturating_mul(b)),
            (Div, Checked) => a.checked_div(b),
            (Div, Wrapping) => divides.then(|| a.wrapping_div(b)),
            (Div, Saturating) => divides.then(|| a.saturating_div(b)),
            (Rem, Checked) => a.checked_rem(b),
            (Rem, Wrapping) => divides.then(|| a.wrapping_rem(b)),
            (DivEuclid, Checked) => a.checked_div_euclid(b),
            (DivEuclid, Wrapping) => divides.then(|| a.wrapping_div_euclid(b)),
            (RemEuclid, Checked) => a.checked_rem_euclid(b),
            (RemEuclid, Wrapping) => divides.then(|| a.wrapping_rem_euclid(b)),
            (BitAnd, _) => Some(a & b),
            (BitOr, _) => Some(a | b),
            (BitXor, _) => Some(a ^ b),
            (Midpoint, _) => Some(a.midpoint(b)),
            (Shr, Checked) => a.checked_shr(amount),
            (Shr, Wrapping) => Some(a.wrapping_shr(amount)),
            (UnboundedShr, _) => Some(a.unbounded_shr(amount)),
            (Shl, Checked) => a.checked_shl(amount),
            (Shl, Wrapping) => Some(a.wrapping_shl(amount)),
            (UnboundedShl, _) => Some(a.unbounded_shl(amount)),
            (Neg, Checked) => a.checked_neg(),
            (Neg, Wrapping) => Some(a.wrapping_neg()),
            (Neg, Saturating) => Some(a.saturating_neg()),
            (Not, _) => Some(!a),
            (Abs, Checked) => a.checked_abs(),
            (Abs, Wrapping) => Some(a.wrapping_abs()),
            (Abs, Saturating) => Some(a.saturating_abs()),
            (Isqrt, _) => a.checked_isqrt(),
            _ => return None,
        });
    }

    /// Right-hand operands of an 8-bit type: every value, and for shifts
    /// also amounts far past the width.
    fn eight_bit_operands(
        op: IntOp,
        ty: IntTy,
    ) -> Vec<Option<i128>> {
        if UNARY.contains(&op) {
            return vec![None];
        }
        let mut result = values(ty)
            .into_iter()
            .map(|it| Some(it.to_i128()))
            .collect::<Vec<_>>();
        if SHIFTS.contains(&op) {
            result.extend((256..=300).chain([u32::MAX as i128]).map(Some));
        }
        return result;
    }

    fn assert_native(
        signed: bool,
        native: impl Fn(IntOp, OverflowPolicy, Int, i128) -> Option<Option<i128>>,
    ) {
        let ty = IntTy::of(signed, 8);
        let mut compared = 0;
        for op in BINARY.into_iter().chain(SHIFTS).chain(UNARY) {
            for policy in POLICIES {
                for lhs in values(ty) {
                    for rhs in eight_bit_operands(op, ty) {
                        let Some(expected) =
                            native(op, policy, lhs, rhs.unwrap_or(0))
                        else {
                            break;
                        };
                        let operand = rhs.map(Int::from_i128);
                        let actual = reference(op, policy, ty, lhs, operand)
                            .map(Int::to_i128);
                        compared += 1;

                        assert_eq!(
                            actual, expected,
                            "{lhs} {op:?} {rhs:?} under {policy:?}"
                        );
                    }
                }
            }
        }
        assert!(compared > 0, "nothing compared");
    }

    #[test]
    fn reference_matches_rust_on_u8() {
        assert_native(false, |op, policy, lhs, rhs| {
            let a = lhs.magnitude() as u8;
            return native_u8(op, policy, a, rhs)
                .map(|it| it.map(|it| it as i128));
        });
    }

    #[test]
    fn reference_matches_rust_on_i8() {
        assert_native(true, |op, policy, lhs, rhs| {
            let a = lhs.to_i128() as i8;
            return native_i8(op, policy, a, rhs)
                .map(|it| it.map(|it| it as i128));
        });
    }

    /// The reference and `eval` agree on every operation, policy, and
    /// operand pair of `operands`, values of `ty`; shifts also take every
    /// amount up to twice the width.
    fn assert_eval(
        ty: IntTy,
        operands: &[Int],
    ) {
        let amounts = (0..=2 * ty.bits as u128 + 1).map(Int::NonNegative);
        let shifted = operands.iter().copied().chain(amounts).map(Some);
        let shifted = shifted.collect::<Vec<_>>();
        let binary = operands.iter().copied().map(Some).collect::<Vec<_>>();
        for op in BINARY.into_iter().chain(SHIFTS).chain(UNARY) {
            let right = match op {
                _ if UNARY.contains(&op) => &vec![None],
                _ if SHIFTS.contains(&op) => &shifted,
                _ => &binary,
            };
            for policy in POLICIES {
                for lhs in operands {
                    for rhs in right {
                        let expected = reference(op, policy, ty, *lhs, *rhs);
                        let actual = eval(op, policy, ty, *lhs, *rhs);

                        assert_eq!(
                            actual, expected,
                            "{lhs} {op:?} {rhs:?} under {policy:?} at {} bits, \
                            signed {}",
                            ty.bits, ty.signed
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn reference_matches_eval_on_unsigned_narrow_types() {
        for bits in 1..=8 {
            let ty = IntTy::of(false, bits);
            assert_eval(ty, &values(ty));
        }
    }

    #[test]
    fn reference_matches_eval_on_signed_narrow_types() {
        for bits in 1..=8 {
            let ty = IntTy::of(true, bits);
            assert_eval(ty, &values(ty));
        }
    }

    #[test]
    fn reference_matches_eval_on_wide_types() {
        for bits in [
            64,
            128,
        ] {
            for signed in [
                false,
                true,
            ] {
                let ty = IntTy::of(signed, bits);
                assert_eval(ty, &edges(ty));
            }
        }
    }
}

/// The prover against the reference on every domain of one interval of 4- and
/// 5-bit types, and on every form of one residue class of the same ones,
/// pointer-sized types included: the slice the fast set runs.
#[cfg(test)]
mod sweeps {
    use super::machinery::*;
    use crate::zmachinery::values::IntTy;

    #[test]
    fn unsigned_four_bit_intervals() {
        let ty = IntTy::of(false, 4);
        sweep([ty; 3], &forms(intervals(ty)), Operands::Every)
            .assert_decisive();
    }

    #[test]
    fn signed_four_bit_intervals() {
        let ty = IntTy::of(true, 4);
        sweep([ty; 3], &forms(intervals(ty)), Operands::Every)
            .assert_decisive();
    }

    /// Pointer-sized types: the domain of the narrowest width, 4, 5, and 6
    /// bits wide at the three widths.
    #[test]
    fn unsigned_pointer_width_intervals() {
        let types = [
            4,
            5,
            6,
        ]
        .map(|bits| IntTy::of(false, bits));
        sweep(types, &forms(intervals(types[0])), Operands::Every)
            .assert_decisive();
    }

    #[test]
    fn signed_pointer_width_intervals() {
        let types = [
            4,
            5,
            6,
        ]
        .map(|bits| IntTy::of(true, bits));
        sweep(types, &forms(intervals(types[0])), Operands::Every)
            .assert_decisive();
    }

    #[test]
    fn unsigned_four_bit_classes() {
        let ty = IntTy::of(false, 4);
        sweep([ty; 3], &classes(ty), Operands::Every).assert_decisive();
    }

    #[test]
    fn signed_four_bit_classes() {
        let ty = IntTy::of(true, 4);
        sweep([ty; 3], &classes(ty), Operands::Every).assert_decisive();
    }

    #[test]
    fn unsigned_pointer_width_classes() {
        let types = [
            4,
            5,
            6,
        ]
        .map(|bits| IntTy::of(false, bits));
        sweep(types, &classes(types[0]), Operands::Every).assert_decisive();
    }

    #[test]
    fn signed_pointer_width_classes() {
        let types = [
            4,
            5,
            6,
        ]
        .map(|bits| IntTy::of(true, bits));
        sweep(types, &classes(types[0]), Operands::Every).assert_decisive();
    }

    #[test]
    fn unsigned_five_bit_intervals() {
        let ty = IntTy::of(false, 5);
        sweep([ty; 3], &forms(intervals(ty)), Operands::Every)
            .assert_decisive();
    }

    #[test]
    fn signed_five_bit_intervals() {
        let ty = IntTy::of(true, 5);
        sweep([ty; 3], &forms(intervals(ty)), Operands::Every)
            .assert_decisive();
    }

    #[test]
    fn unsigned_five_bit_classes() {
        let ty = IntTy::of(false, 5);
        sweep([ty; 3], &classes(ty), Operands::Every).assert_decisive();
    }

    #[test]
    fn signed_five_bit_classes() {
        let ty = IntTy::of(true, 5);
        sweep([ty; 3], &classes(ty), Operands::Every).assert_decisive();
    }
}

/// The sweeps the slow set runs: every domain of one interval of 6- and 8-bit
/// types, and of two of 4- and 5-bit and pointer-sized ones; every form of one
/// residue class of 6-bit types, and of two of 4- and 5-bit ones.
#[cfg(test)]
mod sweeps_slow {
    use super::machinery::*;
    use crate::zmachinery::values::IntTy;

    #[test]
    fn unsigned_six_bit_intervals() {
        let ty = IntTy::of(false, 6);
        sweep([ty; 3], &forms(intervals(ty)), Operands::Every)
            .assert_decisive();
    }

    #[test]
    fn signed_six_bit_intervals() {
        let ty = IntTy::of(true, 6);
        sweep([ty; 3], &forms(intervals(ty)), Operands::Every)
            .assert_decisive();
    }

    #[test]
    fn unsigned_five_bit_unions() {
        let ty = IntTy::of(false, 5);
        sweep([ty; 3], &forms(unions(ty)), Operands::Every).assert_decisive();
    }

    #[test]
    fn signed_five_bit_unions() {
        let ty = IntTy::of(true, 5);
        sweep([ty; 3], &forms(unions(ty)), Operands::Every).assert_decisive();
    }

    #[test]
    fn unsigned_pointer_width_unions() {
        let types = [
            4,
            5,
            6,
        ]
        .map(|bits| IntTy::of(false, bits));
        sweep(types, &forms(unions(types[0])), Operands::Every)
            .assert_decisive();
    }

    #[test]
    fn signed_pointer_width_unions() {
        let types = [
            4,
            5,
            6,
        ]
        .map(|bits| IntTy::of(true, bits));
        sweep(types, &forms(unions(types[0])), Operands::Every)
            .assert_decisive();
    }

    #[test]
    fn unsigned_eight_bit_intervals() {
        let ty = IntTy::of(false, 8);
        sweep([ty; 3], &forms(intervals(ty)), Operands::Every)
            .assert_decisive();
    }

    #[test]
    fn signed_eight_bit_intervals() {
        let ty = IntTy::of(true, 8);
        sweep([ty; 3], &forms(intervals(ty)), Operands::Every)
            .assert_decisive();
    }

    #[test]
    fn unsigned_six_bit_classes() {
        let ty = IntTy::of(false, 6);
        sweep([ty; 3], &classes(ty), Operands::Every).assert_decisive();
    }

    #[test]
    fn signed_six_bit_classes() {
        let ty = IntTy::of(true, 6);
        sweep([ty; 3], &classes(ty), Operands::Every).assert_decisive();
    }

    #[test]
    fn unsigned_four_bit_class_unions() {
        let ty = IntTy::of(false, 4);
        sweep([ty; 3], &class_unions(ty), Operands::Every).assert_decisive();
    }

    #[test]
    fn signed_four_bit_class_unions() {
        let ty = IntTy::of(true, 4);
        sweep([ty; 3], &class_unions(ty), Operands::Every).assert_decisive();
    }

    #[test]
    fn unsigned_five_bit_class_unions() {
        let ty = IntTy::of(false, 5);
        sweep([ty; 3], &class_unions(ty), Operands::Every).assert_decisive();
    }

    #[test]
    fn signed_five_bit_class_unions() {
        let ty = IntTy::of(true, 5);
        sweep([ty; 3], &class_unions(ty), Operands::Every).assert_decisive();
    }

    #[test]
    fn unsigned_four_bit_class_unions_widened() {
        let ty = IntTy::of(false, 4);
        let domains = class_unions(ty);
        sweep_widened([ty; 3], &domains, Operands::Every, 1).assert_decisive();
    }

    #[test]
    fn signed_four_bit_class_unions_widened() {
        let ty = IntTy::of(true, 4);
        let domains = class_unions(ty);
        sweep_widened([ty; 3], &domains, Operands::Every, 1).assert_decisive();
    }

    #[test]
    fn signed_four_bit_unions() {
        let ty = IntTy::of(true, 4);
        sweep([ty; 3], &forms(unions(ty)), Operands::Every).assert_decisive();
    }

    #[test]
    fn signed_four_bit_unions_widened() {
        let ty = IntTy::of(true, 4);
        let domains = forms(unions(ty));
        sweep_widened([ty; 3], &domains, Operands::Every, 1).assert_decisive();
    }

    #[test]
    fn unsigned_four_bit_unions() {
        let ty = IntTy::of(false, 4);
        sweep([ty; 3], &forms(unions(ty)), Operands::Every).assert_decisive();
    }

    /// Widened to one part (E27): every operand is the hull of the domain
    /// in its joined class, checked against the exact domain.
    #[test]
    fn unsigned_four_bit_unions_widened() {
        let ty = IntTy::of(false, 4);
        let domains = forms(unions(ty));
        sweep_widened([ty; 3], &domains, Operands::Every, 1).assert_decisive();
    }
}

/// The facts the `unsafe` forms assume besides closure: `fits_in` (U3, no
/// overflow) on every domain of narrow types; on a corpus of written domains
/// of 8- and 16-bit types, `fits` (8-bit), `excludes_in` at `MIN` (`Neg`'s
/// check), and `signum_closed` against the exact result of every valid value;
/// and on that corpus, every value: the intervals the prover reads agree with
/// membership, and the hull (U1, enum and pattern storage) holds every accepted
/// value. `facts` checks `neg_closed` and `abs_closed`.
#[cfg(test)]
mod facts_slow {
    use typekin_proof::internal::closure::{
        IntOp,
        Operand,
    };

    use super::machinery::*;
    use crate::domain::int::ResolvedDomain;
    use crate::domain::int_closure::fits_in;
    use crate::domain::int_form::Form;
    use crate::domain::syntax::Domain;
    use crate::typ::numeric::proof::DEFAULT_WORK;
    use crate::zmachinery::values::{
        Int,
        IntTy,
        IntervalSet,
        N,
        Width,
    };

    /// Written domains: intervals and unions, holes and lenses whose values
    /// are intervals, periodic forms, and bit-counting ones without a form.
    const SOURCES: &[&str] = &[
        "1..=100",
        "..=100",
        "10..",
        "0..=0",
        "127..=128",
        "-50..=50",
        "-128..=-1",
        "-1..=1",
        "-10..=-2",
        "-10..=-2 | 1..=5",
        "..=-100 | 100..",
        "..=10 | 20..=30",
        "1..=3 | 100..=200",
        "-10..=-5 | 5..=10",
        "..=1000 | 2000..=3000",
        "-300..=300",
        "..=100 & !{50}",
        "!{0}",
        "!{7, 128}",
        "!(10..20)",
        "!(-10..10)",
        "-100..=100 & !{0}",
        "!{-128, 0}",
        "(1..12 | 87..) & !{10}",
        "is_power_of_two",
        "is_positive",
        "abs in 3..=10",
        "abs !in {5}",
        "abs_diff(100) in ..=20",
        "abs_diff(-100) in 50..",
        "div_euclid(10) in 2..=5",
        "div_euclid(10) in -5..=5",
        "isqrt !in {7}",
        "leading_zeros in 2..=4",
        "mul(3)",
        "!mul(4)",
        "(1..12 | 87..) & !{10} & !mul(3)",
        "rem_euclid(16) in {3}",
        "count_ones in {1}",
        "trailing_zeros in 1..",
        "mul(4) & 10..=200",
        "(mul(3) & ..=60) | 100..=110",
    ];

    const SUBJECTS: [N; 4] = [
        N::U008,
        N::I008,
        N::U016,
        N::I016,
    ];

    fn parsed(source: &str) -> Domain {
        let domain = syn::parse_str::<Domain>(source);
        assert!(domain.is_ok(), "{source}");
        return domain.unwrap();
    }

    /// Every source with every subject it resolves for (a domain that
    /// admits every value or none is an error, a literal may not fit).
    pub(crate) fn corpus() -> Vec<(&'static str, N, ResolvedDomain)> {
        let mut result = Vec::new();
        for source in SOURCES {
            let domain = parsed(source);
            let before = result.len();
            for subject in SUBJECTS {
                if let Ok(it) = domain.resolve(subject) {
                    result.push((*source, subject, it));
                }
            }
            assert!(result.len() > before, "{source} resolves for no subject");
        }
        return result;
    }

    #[test]
    fn closure_forms_agree_with_membership() {
        let mut eligible = 0;
        for (source, subject, domain) in corpus() {
            for width in Width::ALL {
                let Ok(form) = domain.closure_form(width)
                else {
                    continue;
                };
                eligible += 1;
                for value in values(subject.at(width)) {
                    assert_eq!(
                        form.contains(value),
                        domain.contains(value, width),
                        "{source} as {subject:?}: {value} at {width} bits"
                    );
                }
            }
        }
        assert!(eligible > 0, "no domain has a form");
    }

    #[test]
    fn hull_holds_every_accepted_value() {
        let mut hulls = 0;
        for (source, subject, domain) in corpus() {
            for width in Width::ALL {
                let Some((lo, hi)) =
                    domain.values(width).ok().and_then(|it| it.hull())
                else {
                    continue;
                };
                hulls += 1;
                let case = format!("{source} as {subject:?} at {width} bits");

                assert!(domain.contains(lo, width), "{case}: {lo} accepted");
                assert!(domain.contains(hi, width), "{case}: {hi} accepted");
                for value in values(subject.at(width)) {
                    let held = lo <= value && value <= hi;

                    assert!(
                        held || !domain.contains(value, width),
                        "{case}: {value} accepted outside {lo}..={hi}"
                    );
                }
            }
        }
        assert!(hulls > 0, "no domain has a hull");
    }

    /// Every operation and right-hand side `fits_in` decides.
    fn fit_questions() -> Vec<(IntOp, Operand)> {
        let mut combos = Vec::new();
        for op in BINARY {
            combos.push((op, Operand::Valid));
            combos.push((op, Operand::Every));
        }
        for op in UNARY {
            combos.push((op, Operand::Unary));
        }
        return combos;
    }

    /// Wherever `fits_in` holds, no exact result of valid operands leaves
    /// the type.
    fn assert_fits(
        ty: IntTy,
        domains: &[Vec<(Int, Int)>],
    ) {
        let mut fitting = 0;
        let mut overflowing = 0;
        let combos = fit_questions();
        for domain in domains {
            let set = IntervalSet::new(domain.clone());
            let valid = members(&Form::of_intervals(&set));
            for (op, rhs) in &combos {
                if !fits_in(*op, *rhs, ty, &set) {
                    overflowing += 1;
                    continue;
                }
                fitting += 1;
                let right = match rhs {
                    Operand::Valid => valid.iter().copied().map(Some).collect(),
                    Operand::Every => {
                        values(ty).into_iter().map(Some).collect()
                    }
                    _ => vec![None],
                };
                for lhs in valid.iter().copied() {
                    for operand in &right {
                        let result = exact(*op, ty, lhs, *operand);
                        let inside = match result {
                            None => true,
                            Some(Exact::Value(it)) => {
                                ty.min <= it && it <= ty.max
                            }
                            Some(_) => false,
                        };

                        assert!(
                            inside,
                            "{domain:?} ({} bits, signed {}): {lhs} {op:?} \
                            {operand:?} is {result:?}, said to fit",
                            ty.bits, ty.signed
                        );
                    }
                }
            }
        }
        assert!(fitting > 0 && overflowing > 0, "{fitting} {overflowing}");
    }

    #[test]
    fn fits_holds_on_unsigned_narrow_types() {
        let four = IntTy::of(false, 4);
        assert_fits(four, &intervals(four));
        assert_fits(four, &unions(four));
        let five = IntTy::of(false, 5);
        assert_fits(five, &intervals(five));
    }

    #[test]
    fn fits_holds_on_signed_narrow_types() {
        let four = IntTy::of(true, 4);
        assert_fits(four, &intervals(four));
        assert_fits(four, &unions(four));
        let five = IntTy::of(true, 5);
        assert_fits(five, &intervals(five));
    }

    /// Wherever `ResolvedDomain::fits` holds of a corpus domain of
    /// `subject`, no exact result of its valid operands leaves the type.
    /// The subject is 8-bit: the same type at every pointer width.
    fn assert_resolved_fits(subject: N) {
        let mut fitting = 0;
        let mut overflowing = 0;
        let ty = subject.at(Width::W64);
        let domains = corpus().into_iter().filter(|it| it.1 == subject);
        for (source, _, domain) in domains {
            let valid = values(ty)
                .into_iter()
                .filter(|it| domain.contains(*it, Width::W64))
                .collect::<Vec<_>>();
            for (op, rhs) in fit_questions() {
                if !domain.fits(op, rhs, DEFAULT_WORK) {
                    overflowing += 1;
                    continue;
                }
                fitting += 1;
                let right = match rhs {
                    Operand::Valid => valid.iter().copied().map(Some).collect(),
                    Operand::Every => {
                        values(ty).into_iter().map(Some).collect()
                    }
                    _ => vec![None],
                };
                for lhs in &valid {
                    for operand in &right {
                        let result = exact(op, ty, *lhs, *operand);
                        let inside = match result {
                            None => true,
                            Some(Exact::Value(it)) => {
                                ty.min <= it && it <= ty.max
                            }
                            Some(_) => false,
                        };

                        assert!(
                            inside,
                            "{source} as {subject:?}: {lhs} {op:?} \
                            {operand:?} is {result:?}, said to fit"
                        );
                    }
                }
            }
        }
        assert!(fitting > 0 && overflowing > 0, "{fitting} {overflowing}");
    }

    #[test]
    fn resolved_fits_holds_on_u8() {
        assert_resolved_fits(N::U008);
    }

    #[test]
    fn resolved_fits_holds_on_i8() {
        assert_resolved_fits(N::I008);
    }

    /// `excludes_in` at `MIN`, which lets `Neg` drop `sequential`'s check:
    /// where it holds, no valid value negates past the type.
    #[test]
    fn excluded_min_negates_inside_the_type() {
        let mut excluding = 0;
        let mut admitting = 0;
        for (source, subject, domain) in corpus() {
            if !subject.is_signed() {
                continue;
            }
            if !domain.excludes_in(|ty| ty.min) {
                admitting += 1;
                continue;
            }
            excluding += 1;
            for width in Width::ALL {
                let ty = subject.at(width);
                let valid = values(ty)
                    .into_iter()
                    .filter(|it| domain.contains(*it, width));
                for value in valid {
                    let negated = exact(IntOp::Neg, ty, value, None);
                    let inside = matches!(
                        negated,
                        Some(Exact::Value(it)) if ty.min <= it && it <= ty.max
                    );

                    assert!(
                        inside,
                        "{source} as {subject:?}: -{value} is {negated:?} at \
                        {width} bits"
                    );
                }
            }
        }
        assert!(excluding > 0 && admitting > 0, "{excluding} {admitting}");
    }

    /// Wherever `signum_closed` holds of a corpus domain, every valid
    /// value's sign (`-1`, `0`, `1`) is valid at every width. Every subject
    /// checks the rule: unsigned ones, which have no `signum`, its positive
    /// half.
    #[test]
    fn signum_closed_holds_on_every_value() {
        let mut proven = 0;
        let mut open = 0;
        for (source, subject, domain) in corpus() {
            if !domain.signum_closed() {
                open += 1;
                continue;
            }
            proven += 1;
            for width in Width::ALL {
                let valid = values(subject.at(width))
                    .into_iter()
                    .filter(|it| domain.contains(*it, width));
                for value in valid {
                    let result = Int::from_i128(value.to_i128().signum());

                    assert!(
                        domain.contains(result, width),
                        "{source} as {subject:?}: signum({value}) is {result} \
                        at {width} bits"
                    );
                }
            }
        }
        assert!(proven > 0 && open > 0, "{proven} {open}");
    }
}

/// `neg_closed` and `abs_closed` on the signed domains of the corpus of
/// `facts_slow`, against the wrapped result of every valid value.
#[cfg(test)]
mod facts {
    use super::facts_slow::corpus;
    use super::machinery::*;
    use crate::domain::int::ResolvedDomain;
    use crate::zmachinery::values::Width;

    /// Wherever `closed` says a domain of a signed corpus subject is closed
    /// under `unary` (wrapping, as `-MIN` and `MIN.abs()` are in a release
    /// build), every valid value's result is valid. Only signed integers
    /// have `Neg` and `abs`.
    fn assert_unary_closed(
        closed: impl Fn(&ResolvedDomain) -> bool,
        unary: impl Fn(i128) -> i128,
    ) {
        let mut proven = 0;
        let mut open = 0;
        for (source, subject, domain) in corpus() {
            if !subject.is_signed() {
                continue;
            }
            if !closed(&domain) {
                open += 1;
                continue;
            }
            proven += 1;
            for width in Width::ALL {
                let ty = subject.at(width);
                let valid = values(ty)
                    .into_iter()
                    .filter(|it| domain.contains(*it, width));
                for value in valid {
                    let result = reduce(ty, unary(value.to_i128()) as u128);

                    assert!(
                        domain.contains(result, width),
                        "{source} as {subject:?}: {value} gives {result} at \
                        {width} bits"
                    );
                }
            }
        }
        assert!(proven > 0 && open > 0, "{proven} {open}");
    }

    #[test]
    fn neg_closed_holds_on_signed_types() {
        assert_unary_closed(ResolvedDomain::neg_closed, |it| -it);
    }

    #[test]
    fn abs_closed_holds_on_signed_types() {
        assert_unary_closed(ResolvedDomain::abs_closed, i128::abs);
    }
}

/// `neg_closed` and `abs_closed` of float domains against Rust's own `-`
/// and `abs`, on every `f32` and `f64` whose bits below the top 16 are
/// zero: both signs, every exponent, NaN, the infinities, and both zeros;
/// `signum_closed` and `select_closed` against every result `core`
/// documents for those values (`min`, `max`, `clamp` on spread samples).
#[cfg(test)]
mod float_facts {
    use crate::domain::float::{
        MathProvider,
        ResolvedFloatDomain,
    };
    use crate::domain::syntax::Domain;
    use crate::zmachinery::values::F;

    const SOURCES: &[&str] = &[
        "-1.0..=1.0",
        "-1.0..1.0",
        "0.0..=1.0",
        "0.0..",
        "0.0.. & !{0.0}",
        "..=-1.0 | 1.0..",
        "!(-2.0..=2.0)",
        "(0.0..1.0 | 10.0..) & !{0.5}",
        "!{0.5}",
        "!{0.0}",
        "!is_nan",
        "is_normal",
        "is_sign_positive",
        "is_sign_negative",
        "abs in ..=1.0",
        "abs in 1.0..=2.0",
        "mul(0.25)",
        "mul(0.5) & 0.0..=4.0",
    ];

    /// Every value of `subject` whose bits below the top 16 are zero.
    fn samples(subject: F) -> Vec<f64> {
        return (0..=u16::MAX)
            .map(|top| match subject {
                F::F032 => f64::from(f32::from_bits(u32::from(top) << 16)),
                F::F064 => f64::from_bits(u64::from(top) << 48),
            })
            .collect();
    }

    /// Every source resolved for `f32` and `f64`.
    fn corpus() -> Vec<(&'static str, F, ResolvedFloatDomain)> {
        let mut result = Vec::new();
        for source in SOURCES {
            let domain = syn::parse_str::<Domain>(source);
            assert!(domain.is_ok(), "{source}");
            let domain = domain.unwrap();
            for subject in [
                F::F032,
                F::F064,
            ] {
                let resolved =
                    domain.resolve_float(subject, MathProvider::Core);
                assert!(resolved.is_ok(), "{source} as {subject:?}");
                result.push((*source, subject, resolved.unwrap()));
            }
        }
        return result;
    }

    /// Wherever `closed` says a corpus domain is closed under `unary`,
    /// every sampled valid value's result is valid.
    fn assert_unary_closed(
        closed: impl Fn(&ResolvedFloatDomain) -> bool,
        unary: impl Fn(f64) -> f64,
    ) {
        let mut proven = 0;
        let mut open = 0;
        for (source, subject, domain) in corpus() {
            if !closed(&domain) {
                open += 1;
                continue;
            }
            proven += 1;
            for value in samples(subject) {
                if !domain.contains(value) {
                    continue;
                }
                let result = unary(value);

                assert!(
                    domain.contains(result),
                    "{source} as {subject:?}: {value:e} gives {result:e}"
                );
            }
        }
        assert!(proven > 0 && open > 0, "{proven} {open}");
    }

    #[test]
    fn neg_closed_holds_on_sampled_values() {
        assert_unary_closed(ResolvedFloatDomain::neg_closed, |it| -it);
    }

    #[test]
    fn abs_closed_holds_on_sampled_values() {
        assert_unary_closed(ResolvedFloatDomain::abs_closed, f64::abs);
    }

    /// A NaN of either sign: `core` leaves a NaN result's sign open.
    const NANS: [f64; 2] = [
        f64::NAN,
        -f64::NAN,
    ];

    /// About `count` valid samples of `subject`, spread evenly, and the
    /// zeros, NaNs, infinities, and ones the domain admits.
    fn operands(
        domain: &ResolvedFloatDomain,
        subject: F,
        count: usize,
    ) -> Vec<f64> {
        let valid = samples(subject)
            .into_iter()
            .filter(|it| domain.contains(*it))
            .collect::<Vec<_>>();
        let special = [
            0.0,
            -0.0,
            f64::NAN,
            -f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            1.0,
            -1.0,
        ];
        let step = valid.len().div_ceil(count).max(1);
        return valid
            .iter()
            .step_by(step)
            .copied()
            .chain(special.into_iter().filter(|it| domain.contains(*it)))
            .collect();
    }

    /// Wherever `closed` says a corpus domain is closed under an operation
    /// of `arity` operands, every result `results` allows for each choice of
    /// valid operands (about `count` per operand) is valid.
    fn assert_closed_over(
        closed: impl Fn(&ResolvedFloatDomain) -> bool,
        arity: u32,
        count: usize,
        results: impl Fn(&[f64]) -> Vec<f64>,
    ) {
        let mut proven = 0;
        let mut open = 0;
        for (source, subject, domain) in corpus() {
            if !closed(&domain) {
                open += 1;
                continue;
            }
            proven += 1;
            let valid = operands(&domain, subject, count);
            let mut chosen = vec![0.0; arity as usize];
            for mut index in 0..valid.len().pow(arity) {
                for it in &mut chosen {
                    *it = valid[index % valid.len()];
                    index /= valid.len();
                }
                for result in results(&chosen) {
                    assert!(
                        domain.contains(result),
                        "{source} as {subject:?}: {chosen:?} gives {result:e}"
                    );
                }
            }
        }
        assert!(proven > 0 && open > 0, "{proven} {open}");
    }

    /// `min` or `max` of `a` and `b`, computed as `actual`: the other where
    /// one is NaN, a NaN of either sign where both are, either where they
    /// compare equal (`+0.0` and `-0.0`).
    fn selected(
        a: f64,
        b: f64,
        actual: f64,
    ) -> Vec<f64> {
        return match (a.is_nan(), b.is_nan()) {
            (true, true) => NANS.to_vec(),
            (true, false) => vec![b],
            (false, true) => vec![a],
            (false, false) if a == b => vec![
                a,
                b,
            ],
            (false, false) => vec![actual],
        };
    }

    #[test]
    fn signum_closed_holds_on_sampled_values() {
        assert_closed_over(
            ResolvedFloatDomain::signum_closed,
            1,
            usize::MAX,
            |it| {
                return match it[0].is_nan() {
                    true => NANS.to_vec(),
                    false => vec![it[0].signum()],
                };
            },
        );
    }

    /// `clamp` on valid bounds in order: `self` where it is NaN, as a NaN of
    /// either sign, and a zero of either sign where the operands hold both.
    #[test]
    fn select_closed_holds_for_clamp() {
        assert_closed_over(ResolvedFloatDomain::select_closed, 3, 24, |it| {
            let (value, min, max) = (it[0], it[1], it[2]);
            if min.is_nan() || max.is_nan() || min > max {
                return Vec::new();
            }
            if value.is_nan() {
                return NANS.to_vec();
            }
            let both_zeros = [
                0.0_f64,
                -0.0,
            ]
            .iter()
            .all(|zero| it.iter().any(|x| x.to_bits() == zero.to_bits()));
            let actual = value.clamp(min, max);
            return match actual == 0.0 && both_zeros {
                true => vec![
                    0.0,
                    -0.0,
                ],
                false => vec![actual],
            };
        });
    }

    mod slow {
        use super::*;

        #[test]
        fn select_closed_holds_for_min_and_max() {
            assert_closed_over(
                ResolvedFloatDomain::select_closed,
                2,
                128,
                |it| {
                    let (a, b) = (it[0], it[1]);
                    let mut results = selected(a, b, a.min(b));
                    results.extend(selected(a, b, a.max(b)));
                    return results;
                },
            );
        }
    }
}

/// A differential over 64- and 128-bit types: domains of one or two
/// intervals whose ends lie near the type's bounds, zero, and the powers of
/// two, from a hand-written generator with a fixed seed (splitmix64), and
/// operands near each interval's ends; it covers what narrow types cannot,
/// `Int`'s `u128` magnitude and results beyond it. The fast set runs a
/// slice, the slow set more.
#[cfg(test)]
mod wide {
    use super::machinery::*;
    use crate::domain::int_form::{
        Form,
        Piece,
        first_member,
        last_member,
    };
    use crate::zmachinery::values::{
        Int,
        IntTy,
        IntervalSet,
    };

    /// splitmix64: a fixed seed gives the same domains on every run.
    pub(crate) struct SplitMix(u64);

    impl SplitMix {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut it = self.0;
            it = (it ^ (it >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            it = (it ^ (it >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            return it ^ (it >> 31);
        }

        fn below(
            &mut self,
            count: usize,
        ) -> usize {
            return (self.next() % count as u64) as usize;
        }

        fn wide(&mut self) -> u128 {
            return (self.next() as u128) << 64 | self.next() as u128;
        }
    }

    /// An interval end: near a bound, zero, or a power of two three times
    /// in four, else any value.
    fn end(
        random: &mut SplitMix,
        ty: IntTy,
        pool: &[Int],
    ) -> Int {
        return match random.below(4) {
            0 => reduce(ty, random.wide()),
            _ => pool[random.below(pool.len())],
        };
    }

    fn interval(
        random: &mut SplitMix,
        ty: IntTy,
        pool: &[Int],
    ) -> (Int, Int) {
        let (a, b) = (end(random, ty, pool), end(random, ty, pool));
        return (a.min(b), a.max(b));
    }

    /// The moduli of wide class forms.
    const WIDE_MODULI: [u128; 7] = [
        2,
        3,
        4,
        6,
        8,
        16,
        1000,
    ];

    /// `count` domains of `ty`: one interval, two with a gap between, or
    /// one residue class over an interval.
    pub(crate) fn domains(
        ty: IntTy,
        count: usize,
        seed: u64,
    ) -> Vec<Form> {
        let mut random = SplitMix(seed);
        let pool = pool(ty);
        let mut result = Vec::with_capacity(count);
        while result.len() < count {
            let first = interval(&mut random, ty, &pool);
            match random.below(3) {
                0 => {
                    result.push(Form::of_intervals(&IntervalSet::new(vec![
                        first,
                    ])));
                    continue;
                }
                1 => {
                    let modulus = WIDE_MODULI[random.below(WIDE_MODULI.len())];
                    let residue = random.next() as u128 % modulus;
                    let lo = first_member(first.0, residue, modulus);
                    let hi = last_member(first.1, residue, modulus);
                    if let Some(lo) = lo.filter(|it| *it <= hi) {
                        result.push(Form {
                            modulus,
                            pieces: vec![Piece { residue, lo, hi }],
                        });
                    }
                    continue;
                }
                _ => {}
            }
            let second = interval(&mut random, ty, &pool);
            let (low, high) = match first.0 <= second.0 {
                true => (first, second),
                false => (second, first),
            };
            let gap = low.1.successor().and_then(Int::successor);
            if gap.is_some_and(|it| it <= high.0) {
                result.push(Form::of_intervals(&IntervalSet::new(vec![
                    low,
                    high,
                ])));
            }
        }
        return result;
    }

    pub(crate) const SLICE: usize = 150;

    #[test]
    fn unsigned_64_bit_domains() {
        let ty = IntTy::of(false, 64);
        let domains = domains(ty, SLICE, 0x7E57_0064);
        sweep([ty; 3], &domains, Operands::Sampled).assert_decisive();
    }

    #[test]
    fn signed_64_bit_domains() {
        let ty = IntTy::of(true, 64);
        let domains = domains(ty, SLICE, 0x7E57_1064);
        sweep([ty; 3], &domains, Operands::Sampled).assert_decisive();
    }

    #[test]
    fn unsigned_128_bit_domains() {
        let ty = IntTy::of(false, 128);
        let domains = domains(ty, SLICE, 0x7E57_0128);
        sweep([ty; 3], &domains, Operands::Sampled).assert_decisive();
    }

    #[test]
    fn signed_128_bit_domains() {
        let ty = IntTy::of(true, 128);
        let domains = domains(ty, SLICE, 0x7E57_1128);
        sweep([ty; 3], &domains, Operands::Sampled).assert_decisive();
    }

    /// Pointer-sized types: 16, 32, and 64 bits at the three widths, the
    /// domain of the narrowest.
    #[test]
    fn unsigned_pointer_width_domains() {
        let types = [
            16,
            32,
            64,
        ]
        .map(|bits| IntTy::of(false, bits));
        let domains = domains(types[0], SLICE, 0x007E_5705);
        sweep(types, &domains, Operands::Sampled).assert_decisive();
    }

    #[test]
    fn signed_pointer_width_domains() {
        let types = [
            16,
            32,
            64,
        ]
        .map(|bits| IntTy::of(true, bits));
        let domains = domains(types[0], SLICE, 0x007E_5715);
        sweep(types, &domains, Operands::Sampled).assert_decisive();
    }
}

/// The wide differential with more domains, which the slow set runs.
#[cfg(test)]
mod wide_slow {
    use super::machinery::*;
    use super::wide::domains;
    use crate::zmachinery::values::IntTy;

    const COUNT: usize = 3000;

    #[test]
    fn unsigned_64_bit_domains() {
        let ty = IntTy::of(false, 64);
        let domains = domains(ty, COUNT, 0xF0_0064);
        sweep([ty; 3], &domains, Operands::Sampled).assert_decisive();
    }

    #[test]
    fn signed_64_bit_domains() {
        let ty = IntTy::of(true, 64);
        let domains = domains(ty, COUNT, 0xF0_1064);
        sweep([ty; 3], &domains, Operands::Sampled).assert_decisive();
    }

    #[test]
    fn unsigned_128_bit_domains() {
        let ty = IntTy::of(false, 128);
        let domains = domains(ty, COUNT, 0xF0_0128);
        sweep([ty; 3], &domains, Operands::Sampled).assert_decisive();
    }

    #[test]
    fn signed_128_bit_domains() {
        let ty = IntTy::of(true, 128);
        let domains = domains(ty, COUNT, 0xF0_1128);
        sweep([ty; 3], &domains, Operands::Sampled).assert_decisive();
    }
}

/// The enumeration engine that proves `prove` entries over callbacks:
/// `closure::apply` against the reference on every operand of `u8` and `i8`
/// and on sampled operands of wider types, `closure::Values::with_pieces` against
/// the members of forms, and `closure::closed` against a search of every
/// operand pair over fixed and sampled sets of valid values.
#[cfg(test)]
mod enumeration {
    use typekin_proof::internal::closure::{
        self,
        IntOp,
        Operand,
        OverflowPolicy,
        Values,
    };

    use super::machinery::*;
    use crate::domain::int_form::{
        Form,
        Piece,
        first_member,
        last_member,
    };
    use crate::zmachinery::values::{
        Int,
        IntTy,
        IntervalSet,
    };

    /// The value of `ty` whose bits the engine stores as `raw`.
    fn value_of(
        ty: IntTy,
        raw: u128,
    ) -> Int {
        return match ty.signed {
            true => Int::from_i128(raw as i128),
            false => Int::NonNegative(raw),
        };
    }

    /// The engine's result of `op` on `lhs` and `rhs`.
    fn apply(
        op: IntOp,
        policy: OverflowPolicy,
        ty: IntTy,
        lhs: Int,
        rhs: Option<Int>,
    ) -> Option<Int> {
        let rhs = rhs.map_or(0, Int::pattern);
        return closure::apply(
            op,
            policy,
            ty.signed,
            ty.bits,
            lhs.pattern(),
            rhs,
        )
        .map(|it| value_of(ty, it));
    }

    /// The operations with the right operands the engine takes for them on
    /// `ty`: every value of the primitive only on 8-bit types.
    fn operations(ty: IntTy) -> Vec<(IntOp, Operand)> {
        let rights: &[Operand] = match ty.bits {
            8 => &[
                Operand::Valid,
                Operand::Every,
            ],
            _ => &[Operand::Valid],
        };
        let binary = BINARY.into_iter().flat_map(|op| {
            return rights.iter().map(move |it| (op, *it));
        });
        let shifts = SHIFTS.into_iter().map(|op| (op, Operand::ShiftAmount));
        let unary = UNARY.into_iter().map(|op| (op, Operand::Unary));
        return binary.chain(shifts).chain(unary).collect();
    }

    /// The engine and the reference agree on `operands` of `ty`, each with
    /// each, and on every shift amount up to twice the width and one more,
    /// beyond which `Wrapping` masks them alike.
    fn assert_apply(
        ty: IntTy,
        operands: &[Int],
    ) {
        let binary = operands.iter().copied().map(Some).collect::<Vec<_>>();
        let amounts = (0..=2 * u128::from(ty.bits) + 1)
            .map(|it| Some(Int::NonNegative(it)))
            .collect::<Vec<_>>();
        let unary = vec![None];
        let mut compared = 0;
        for op in BINARY.into_iter().chain(SHIFTS).chain(UNARY) {
            let rights = match () {
                () if SHIFTS.contains(&op) => &amounts,
                () if UNARY.contains(&op) => &unary,
                () => &binary,
            };
            for policy in POLICIES {
                for &lhs in operands {
                    for &rhs in rights {
                        let expected = reference(op, policy, ty, lhs, rhs);
                        let actual = apply(op, policy, ty, lhs, rhs);
                        compared += 1;

                        assert_eq!(
                            actual, expected,
                            "{lhs} {op:?} {rhs:?} under {policy:?}, signed \
                            {}, {} bits",
                            ty.signed, ty.bits
                        );
                    }
                }
            }
        }
        assert!(compared > 0, "nothing compared");
    }

    /// The members of `form`, counted one by one.
    fn listed(form: &Form) -> Vec<Int> {
        let mut result = Vec::new();
        for piece in &form.pieces {
            let mut value = piece.lo;
            while value <= piece.hi {
                result.push(value);
                match value.checked_add(Int::NonNegative(form.modulus)) {
                    Some(it) => value = it,
                    None => break,
                }
            }
        }
        result.sort();
        return result;
    }

    /// The engine's values, from the smallest.
    fn contents(
        ty: IntTy,
        values: &Values,
    ) -> Vec<Int> {
        return (0..values.len())
            .map(|it| value_of(ty, values.get(it)))
            .collect();
    }

    /// `with_pieces` lists the members of `form`, as the macro publishes it.
    fn assert_with_pieces(
        ty: IntTy,
        form: &Form,
    ) {
        let values = empty(ty).with_pieces(&form.data());

        assert_eq!(
            contents(ty, &values),
            listed(form),
            "modulus {}, signed {}, {} bits",
            form.modulus,
            ty.signed,
            ty.bits
        );
    }

    #[test]
    fn with_pieces_lists_the_members_of_eight_bit_forms() {
        for signed in [
            false,
            true,
        ] {
            let ty = IntTy::of(signed, 8);
            for form in classes(ty).iter().step_by(7) {
                assert_with_pieces(ty, form);
            }
            for interval in intervals(ty).iter().step_by(13) {
                let form =
                    Form::of_intervals(&IntervalSet::new(interval.clone()));
                assert_with_pieces(ty, &form);
            }
        }
    }

    /// Forms of `ty` with at most 256 members: a class of each modulus near
    /// both ends of the type.
    fn wide_forms(ty: IntTy) -> Vec<Form> {
        let mut result = Vec::new();
        for modulus in [
            1,
            3,
            8,
        ] {
            for residue in 0..modulus {
                let span = Int::NonNegative(modulus * 99);
                let lo = first_member(ty.min, residue, modulus)
                    .expect("a member near the minimum");
                let hi = last_member(
                    lo.checked_add(span).expect("room above the minimum"),
                    residue,
                    modulus,
                );
                let top = last_member(ty.max, residue, modulus);
                let start = top.checked_sub(span).expect("room below the max");
                let pieces = vec![
                    Piece { residue, lo, hi },
                    Piece {
                        residue,
                        lo: start,
                        hi: top,
                    },
                ];
                result.push(Form { modulus, pieces });
            }
        }
        return result;
    }

    #[test]
    fn with_pieces_lists_the_members_of_wide_forms() {
        for bits in [
            16,
            32,
            64,
            128,
        ] {
            for signed in [
                false,
                true,
            ] {
                let ty = IntTy::of(signed, bits);
                for form in wide_forms(ty) {
                    assert_with_pieces(ty, &form);
                }
            }
        }
    }

    /// The engine's set without any value.
    fn empty(ty: IntTy) -> Values {
        return match ty.signed {
            true => Values::of_signed(ty.bits),
            false => Values::of_unsigned(ty.bits),
        };
    }

    /// The engine's set of `valid`, which is sorted.
    fn values_of(
        ty: IntTy,
        valid: &[Int],
    ) -> Values {
        let mut values = empty(ty);
        for value in valid {
            values.insert(value.pattern());
        }
        return values;
    }

    /// The first counterexample of `op` over `valid` in the engine's order,
    /// found pair by pair with the reference: the left operands from the
    /// smallest, then the right ones.
    fn searched(
        ty: IntTy,
        valid: &[Int],
        (op, operand): (IntOp, Operand),
        policy: OverflowPolicy,
    ) -> Option<(Int, Option<Int>, Int)> {
        let rights = match operand {
            Operand::Valid => valid.iter().copied().map(Some).collect(),
            Operand::Every => values(ty).into_iter().map(Some).collect(),
            Operand::ShiftAmount => (0..=u128::from(ty.bits))
                .map(|it| Some(Int::NonNegative(it)))
                .collect::<Vec<_>>(),
            Operand::Unary => vec![None],
        };
        for &lhs in valid {
            for &rhs in &rights {
                let Some(result) = reference(op, policy, ty, lhs, rhs)
                else {
                    continue;
                };
                if valid.binary_search(&result).is_err() {
                    return Some((lhs, rhs, result));
                }
            }
        }
        return None;
    }

    /// `closed` finds what `searched` finds, for every operation, right
    /// operand, and policy over `valid`, which is sorted; returns how many
    /// were closed.
    fn assert_closed(
        ty: IntTy,
        valid: &[Int],
    ) -> usize {
        let values = values_of(ty, valid);
        let mut closed = 0;
        for operation in operations(ty) {
            for policy in POLICIES {
                let (op, operand) = operation;
                let expected = searched(ty, valid, operation, policy);
                let actual =
                    closure::closed(&values, op, policy, operand).map(|it| {
                        return (
                            Int::from(it.lhs),
                            it.rhs.map(Int::from),
                            Int::from(it.result),
                        );
                    });
                closed += usize::from(expected.is_none());

                assert_eq!(
                    actual, expected,
                    "{op:?} {operand:?} under {policy:?}, signed {}, {} bits",
                    ty.signed, ty.bits
                );
            }
        }
        return closed;
    }

    /// The values of the 8-bit type that `valid` accepts.
    fn accepted(
        signed: bool,
        mut valid: impl FnMut(i128) -> bool,
    ) -> (IntTy, Vec<Int>) {
        let ty = IntTy::of(signed, 8);
        let values = values(ty)
            .into_iter()
            .filter(|it| valid(it.to_i128()))
            .collect();
        return (ty, values);
    }

    #[test]
    fn closed_matches_the_search_on_even_u8() {
        let (ty, valid) = accepted(false, |it| it % 2 == 0);

        let closed = assert_closed(ty, &valid);
        assert!(closed > 0, "nothing closed over the even values");
    }

    #[test]
    fn closed_matches_the_search_on_odd_i8() {
        let (ty, valid) = accepted(true, |it| it % 2 != 0);

        let closed = assert_closed(ty, &valid);
        assert!(closed > 0, "nothing closed over the odd values");
    }

    #[test]
    fn closed_matches_the_search_on_a_range_of_u8() {
        let (ty, valid) = accepted(false, |it| it <= 100);

        assert_closed(ty, &valid);
    }

    #[test]
    fn closed_matches_the_search_on_powers_of_two_u8() {
        // `1 << 8` is the first unbounded shift that leaves the powers.
        let (ty, valid) = accepted(false, |it| it.count_ones() == 1);

        assert_closed(ty, &valid);
    }

    /// splitmix64 with a fixed seed: the same values on every run.
    fn sampler(seed: u64) -> impl FnMut() -> u64 {
        let mut state = seed;
        return move || {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut it = state;
            it = (it ^ (it >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            it = (it ^ (it >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            return it ^ (it >> 31);
        };
    }

    mod slow {
        use super::*;

        #[test]
        fn closed_matches_the_search_on_every_i8() {
            let (ty, valid) = accepted(true, |_| true);

            let closed = assert_closed(ty, &valid);
            assert_eq!(closed, operations(ty).len() * POLICIES.len());
        }

        #[test]
        fn closed_matches_the_search_on_sampled_tables() {
            let mut next = sampler(0xE0_0008);
            for signed in [
                false,
                true,
            ] {
                for _ in 0..4 {
                    // Dense tables, so that some operations are closed.
                    let (ty, valid) = accepted(signed, |_| next() % 16 != 0);
                    assert_closed(ty, &valid);
                }
            }
        }

        #[test]
        fn closed_matches_the_search_on_wide_types() {
            let mut next = sampler(0xE0_0128);
            for bits in [
                16,
                32,
                64,
                128,
            ] {
                for signed in [
                    false,
                    true,
                ] {
                    let ty = IntTy::of(signed, bits);
                    // Near the ends of the type, where results overflow.
                    let mut sets = vec![pool(ty)];
                    for form in wide_forms(ty) {
                        sets.push(listed(&form));
                    }
                    // Small values, where few results leave them.
                    sets.push((0..=255).map(Int::NonNegative).collect());
                    sets.push(vec![
                        Int::NonNegative(0),
                        Int::NonNegative(1),
                    ]);
                    let sampled = sets
                        .iter()
                        .map(|set| {
                            return set
                                .iter()
                                .copied()
                                .filter(|_| next() % 4 != 0)
                                .collect::<Vec<_>>();
                        })
                        .collect::<Vec<_>>();
                    let mut closed = 0;
                    for valid in sets.iter().chain(&sampled) {
                        closed += assert_closed(ty, valid);
                    }
                    assert!(closed > 0, "nothing closed on {bits} bits");
                }
            }
        }

        #[test]
        fn operations_match_the_reference_on_i8() {
            let ty = IntTy::of(true, 8);
            assert_apply(ty, &values(ty));
        }

        #[test]
        fn operations_match_the_reference_on_u8() {
            let ty = IntTy::of(false, 8);
            assert_apply(ty, &values(ty));
        }

        #[test]
        fn operations_match_the_reference_on_wide_types() {
            for bits in [
                16,
                32,
                64,
                128,
            ] {
                for signed in [
                    false,
                    true,
                ] {
                    let ty = IntTy::of(signed, bits);
                    assert_apply(ty, &pool(ty));
                }
            }
        }
    }
}
