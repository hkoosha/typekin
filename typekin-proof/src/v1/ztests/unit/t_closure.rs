//! The enumeration that proves operations under your own functions, against
//! Rust's own arithmetic: `apply` on every operand of `u8` and `i8` and on
//! sampled operands of wider types, and `closed` against a search of every
//! operand pair over fixed and sampled sets of valid values. For 8-bit types
//! the search also checks both loops, `closed_bytes` and `closed_any`. Loops
//! over generated tables of cases are deliberate here.

/// What Rust's own methods give for an operation.
#[cfg(test)]
mod reference {
    use crate::v1::internal::closure::{
        IntOp,
        OverflowPolicy,
    };

    /// A primitive type. Values are bits as in
    /// [`Values`](crate::v1::internal::closure::Values).
    #[derive(Clone, Copy)]
    pub(super) struct Primitive {
        pub(super) signed: bool,
        pub(super) bits: u32,
        pub(super) min: u128,
        pub(super) max: u128,
        /// The result of an operation on two values, `None` if there is none.
        /// The second one is the amount of a shift. An operation with only one
        /// value ignores it.
        pub(super) result:
            fn(IntOp, OverflowPolicy, u128, u128) -> Option<u128>,
    }

    /// A [`Primitive`]. The functions are those whose name or result type
    /// depends on the sign.
    macro_rules! primitive {
        (signed $ty:ident) => {
            primitive!(
                $ty,
                true,
                $ty::checked_abs,
                $ty::wrapping_abs,
                $ty::saturating_abs,
                $ty::saturating_neg,
                $ty::checked_isqrt
            )
        };
        (unsigned $ty:ident) => {
            primitive!(
                $ty,
                false,
                Some,
                core::convert::identity,
                core::convert::identity,
                |_: $ty| 0,
                |it: $ty| Some(it.isqrt())
            )
        };
        (
            $ty:ident,
            $signed:literal,
            $checked_abs:expr,
            $wrapping_abs:expr,
            $saturating_abs:expr,
            $saturating_neg:expr,
            $isqrt:expr
        ) => {{
            fn result(
                op: IntOp,
                policy: OverflowPolicy,
                lhs: u128,
                rhs: u128,
            ) -> Option<u128> {
                use IntOp::*;
                use OverflowPolicy::*;

                let (a, b) = (lhs as $ty, rhs as $ty);
                let amount = rhs as u32;
                let divides = matches!(op, Div | Rem | DivEuclid | RemEuclid);
                if divides && b == 0 {
                    return None;
                }
                let result: Option<$ty> = match (op, policy) {
                    (BitAnd, _) => Some(a & b),
                    (BitOr, _) => Some(a | b),
                    (BitXor, _) => Some(a ^ b),
                    (Not, _) => Some(!a),
                    (Midpoint, _) => Some(a.midpoint(b)),
                    (Isqrt, _) => $isqrt(a),
                    (UnboundedShr, _) => Some(a.unbounded_shr(amount)),
                    (UnboundedShl, _) => Some(a.unbounded_shl(amount)),

                    (Add, Checked) => a.checked_add(b),
                    (Sub, Checked) => a.checked_sub(b),
                    (Mul, Checked) => a.checked_mul(b),
                    (Div, Checked) => a.checked_div(b),
                    (Rem, Checked) => a.checked_rem(b),
                    (DivEuclid, Checked) => a.checked_div_euclid(b),
                    (RemEuclid, Checked) => a.checked_rem_euclid(b),
                    (Neg, Checked) => a.checked_neg(),
                    (Abs, Checked) => $checked_abs(a),

                    (Add, Wrapping) => Some(a.wrapping_add(b)),
                    (Sub, Wrapping) => Some(a.wrapping_sub(b)),
                    (Mul, Wrapping) => Some(a.wrapping_mul(b)),
                    (Div, Wrapping) => Some(a.wrapping_div(b)),
                    (DivEuclid, Wrapping) => Some(a.wrapping_div_euclid(b)),
                    (Neg, Wrapping) => Some(a.wrapping_neg()),
                    (Abs, Wrapping) => Some($wrapping_abs(a)),
                    (Shr, Wrapping) => Some(a.wrapping_shr(amount)),
                    (Shl, Wrapping) => Some(a.wrapping_shl(amount)),

                    (Add, Saturating) => Some(a.saturating_add(b)),
                    (Sub, Saturating) => Some(a.saturating_sub(b)),
                    (Mul, Saturating) => Some(a.saturating_mul(b)),
                    (Div, Saturating) => Some(a.saturating_div(b)),
                    // Only `MIN / -1` doesn't fit.
                    (DivEuclid, Saturating) => {
                        Some(a.checked_div_euclid(b).unwrap_or($ty::MAX))
                    }
                    (Neg, Saturating) => Some($saturating_neg(a)),
                    (Abs, Saturating) => Some($saturating_abs(a)),

                    // A remainder always fits.
                    (Rem, Wrapping | Saturating) => Some(a.wrapping_rem(b)),
                    (RemEuclid, Wrapping | Saturating) => {
                        Some(a.wrapping_rem_euclid(b))
                    }
                    (Shr, Checked | Saturating) => a.checked_shr(amount),
                    (Shl, Checked | Saturating) => a.checked_shl(amount),
                };
                return result.map(|it| it as u128);
            }

            Primitive {
                signed: $signed,
                bits: $ty::BITS,
                min: $ty::MIN as u128,
                max: $ty::MAX as u128,
                result,
            }
        }};
    }

    pub(super) const U8: Primitive = primitive!(unsigned u8);
    pub(super) const I8: Primitive = primitive!(signed i8);

    pub(super) const WIDE: [Primitive; 8] = [
        primitive!(unsigned u16),
        primitive!(signed i16),
        primitive!(unsigned u32),
        primitive!(signed i32),
        primitive!(unsigned u64),
        primitive!(signed i64),
        primitive!(unsigned u128),
        primitive!(signed i128),
    ];
}

#[cfg(test)]
mod enumeration {
    extern crate std;

    use std::vec;
    use std::vec::Vec;

    use super::reference::{
        I8,
        Primitive,
        U8,
        WIDE,
    };
    use crate::v1::internal::closure::{
        IntOp,
        Operand,
        OverflowPolicy,
        Question,
        Values,
        apply,
        closed,
        closed_any,
        closed_bytes,
    };

    const POLICIES: [OverflowPolicy; 3] = [
        OverflowPolicy::Checked,
        OverflowPolicy::Wrapping,
        OverflowPolicy::Saturating,
    ];

    const BINARY: [IntOp; 11] = [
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

    const SHIFTS: [IntOp; 4] = [
        IntOp::Shr,
        IntOp::UnboundedShr,
        IntOp::Shl,
        IntOp::UnboundedShl,
    ];

    const UNARY: [IntOp; 4] = [
        IntOp::Neg,
        IntOp::Not,
        IntOp::Abs,
        IntOp::Isqrt,
    ];

    impl Primitive {
        /// Orders the values of this type by their bits.
        fn key(
            self,
            value: u128,
        ) -> u128 {
            return match self.signed {
                true => value ^ (1 << 127),
                false => value,
            };
        }

        fn has(
            self,
            value: u128,
        ) -> bool {
            let key = self.key(value);
            return self.key(self.min) <= key && key <= self.key(self.max);
        }

        /// The values of this type among `values`, from the smallest.
        fn sorted(
            self,
            mut values: Vec<u128>,
        ) -> Vec<u128> {
            values.retain(|it| self.has(*it));
            values.sort_by_key(|it| self.key(*it));
            values.dedup();
            return values;
        }

        /// Every value of an 8-bit type.
        fn every(self) -> Vec<u128> {
            assert_eq!(self.bits, 8, "too many values to enumerate");
            return (0..256).map(|it| self.min.wrapping_add(it)).collect();
        }

        /// Values near the bounds, zero, and the powers of two that type widths
        /// meet.
        fn pool(self) -> Vec<u128> {
            let powers = [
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
            ];
            let near = powers
                .into_iter()
                .map(|it| 1u128 << it)
                .flat_map(|it| {
                    return [
                        it,
                        it.wrapping_neg(),
                    ];
                })
                .chain([
                    self.min,
                    self.max,
                    0,
                ])
                .flat_map(|it| {
                    (0..5).map(move |by| it.wrapping_sub(2).wrapping_add(by))
                });
            return self.sorted(near.collect());
        }
    }

    /// `apply` and the reference agree on `operands` of `ty`, each with each,
    /// and on every shift amount up to twice the width and one more, beyond
    /// which `Wrapping` masks them alike.
    fn assert_apply(
        ty: Primitive,
        operands: &[u128],
    ) {
        let (signed, bits) = (ty.signed, ty.bits);
        let amounts = (0..=2 * u128::from(bits) + 1).collect::<Vec<_>>();
        let mut compared = 0;
        for op in BINARY.into_iter().chain(SHIFTS).chain(UNARY) {
            let rights = match () {
                () if SHIFTS.contains(&op) => &amounts,
                () if UNARY.contains(&op) => &[0][..],
                () => operands,
            };
            for policy in POLICIES {
                for &lhs in operands {
                    for &rhs in rights {
                        let expected = (ty.result)(op, policy, lhs, rhs);
                        let actual = apply(op, policy, signed, bits, lhs, rhs);
                        compared += 1;

                        assert_eq!(
                            actual, expected,
                            "{lhs:#x} {op:?} {rhs:#x} under {policy:?}, \
                            signed {signed}, {bits} bits"
                        );
                    }
                }
            }
        }
        assert!(compared > 0, "nothing compared");
    }

    /// The operations with what `closed` can try on the right for them: every
    /// value of the primitive only on 8-bit types.
    fn operations(ty: Primitive) -> Vec<(IntOp, Operand)> {
        let rights: &[Operand] = match ty.bits {
            8 => &[
                Operand::Valid,
                Operand::Every,
            ],
            _ => &[Operand::Valid],
        };
        let binary = BINARY
            .into_iter()
            .flat_map(|op| rights.iter().map(move |it| (op, *it)));
        let shifts = SHIFTS.into_iter().map(|op| (op, Operand::ShiftAmount));
        let unary = UNARY.into_iter().map(|op| (op, Operand::Unary));
        return binary.chain(shifts).chain(unary).collect();
    }

    /// Whether no result leaves `valid`, tried pair by pair with the reference.
    fn searched(
        ty: Primitive,
        valid: &[u128],
        Question { op, rhs, policy }: Question,
    ) -> bool {
        let rights = match rhs {
            Operand::Valid => valid.to_vec(),
            Operand::Every => ty.every(),
            Operand::ShiftAmount => (0..=u128::from(ty.bits)).collect(),
            Operand::Unary => vec![0],
        };
        return valid.iter().all(|&lhs| {
            return rights.iter().all(|&rhs| {
                let Some(result) = (ty.result)(op, policy, lhs, rhs)
                else {
                    return true;
                };
                let found = valid.binary_search_by_key(&ty.key(result), |it| {
                    return ty.key(*it);
                });
                return found.is_ok();
            });
        });
    }

    /// `closed` answers what `searched` finds, for every operation, right
    /// operand, and policy over `valid`, which is sorted; returns how many
    /// were closed. On 8-bit types both loops have to agree.
    fn assert_closed(
        ty: Primitive,
        valid: &[u128],
    ) -> usize {
        let mut values = match ty.signed {
            true => Values::of_signed(ty.bits),
            false => Values::of_unsigned(ty.bits),
        };
        for value in valid {
            values.insert(*value);
        }
        let mut count = 0;
        for (op, rhs) in operations(ty) {
            for policy in POLICIES {
                let question = Question { op, rhs, policy };
                let expected = searched(ty, valid, question);
                count += usize::from(expected);
                let mut answers = vec![
                    closed(&values, question),
                    closed_any(&values, question),
                ];
                if ty.bits == 8
                    && matches!(rhs, Operand::Valid | Operand::Every)
                {
                    answers.push(closed_bytes(&values, question));
                }

                for actual in answers {
                    assert_eq!(
                        actual, expected,
                        "{question:?}, signed {}, {} bits",
                        ty.signed, ty.bits
                    );
                }
            }
        }
        return count;
    }

    /// The values of the 8-bit type that `valid` accepts.
    fn accepted(
        ty: Primitive,
        mut valid: impl FnMut(i128) -> bool,
    ) -> Vec<u128> {
        let mut values = ty.every();
        values.retain(|it| valid(*it as i128));
        return values;
    }

    #[test]
    fn question_survives_its_code() {
        let rights = [
            Operand::Valid,
            Operand::Every,
            Operand::ShiftAmount,
            Operand::Unary,
        ];
        for op in BINARY.into_iter().chain(SHIFTS).chain(UNARY) {
            for rhs in rights {
                for policy in POLICIES {
                    let question = Question { op, rhs, policy };

                    let decoded = Question::of_code(question.code());

                    assert_eq!(decoded, question);
                }
            }
        }
    }

    #[test]
    fn closed_matches_the_search_on_even_u8() {
        let valid = accepted(U8, |it| it % 2 == 0);

        let closed = assert_closed(U8, &valid);
        assert!(closed > 0, "nothing closed over the even values");
    }

    #[test]
    fn closed_matches_the_search_on_odd_i8() {
        let valid = accepted(I8, |it| it % 2 != 0);

        let closed = assert_closed(I8, &valid);
        assert!(closed > 0, "nothing closed over the odd values");
    }

    #[test]
    fn closed_matches_the_search_on_powers_of_two_u8() {
        // `1 << 8` is the first unbounded shift that leaves the powers.
        let valid = accepted(U8, |it| it.count_ones() == 1);

        assert_closed(U8, &valid);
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
        fn closed_matches_the_search_on_a_range_of_u8() {
            let valid = accepted(U8, |it| it <= 100);

            assert_closed(U8, &valid);
        }

        #[test]
        fn closed_matches_the_search_on_every_i8() {
            let valid = accepted(I8, |_| true);

            let closed = assert_closed(I8, &valid);
            assert_eq!(closed, operations(I8).len() * POLICIES.len());
        }

        #[test]
        fn closed_matches_the_search_on_sampled_tables() {
            let mut next = sampler(0xE0_0008);
            for ty in [
                U8,
                I8,
            ] {
                for _ in 0..4 {
                    // Dense tables, so that some operations are closed.
                    let valid = accepted(ty, |_| next() % 16 != 0);
                    assert_closed(ty, &valid);
                }
            }
        }

        /// Sets of at most 256 values of a wide type.
        fn wide_sets(ty: Primitive) -> Vec<Vec<u128>> {
            // Near the ends of the type, where results overflow.
            let mut sets = vec![ty.pool()];
            for step in [
                1,
                3,
                8,
            ] {
                for start in 0..step {
                    let offsets = (0..100).map(|it| start + it * step);
                    let ends = offsets.flat_map(|it| {
                        return [
                            ty.min.wrapping_add(it),
                            ty.max.wrapping_sub(it),
                        ];
                    });
                    sets.push(ty.sorted(ends.collect()));
                }
            }
            // Small values, where few results leave them.
            sets.push((0..256).collect());
            sets.push(vec![
                0,
                1,
            ]);
            return sets;
        }

        #[test]
        fn closed_matches_the_search_on_wide_types() {
            let mut next = sampler(0xE0_0128);
            for ty in WIDE {
                let mut closed = 0;
                for valid in wide_sets(ty) {
                    closed += assert_closed(ty, &valid);
                    let mut sampled = valid;
                    sampled.retain(|_| next() % 4 != 0);
                    closed += assert_closed(ty, &sampled);
                }
                assert!(closed > 0, "nothing closed on {} bits", ty.bits);
            }
        }

        #[test]
        fn operations_match_the_reference_on_i8() {
            assert_apply(I8, &I8.every());
        }

        #[test]
        fn operations_match_the_reference_on_u8() {
            assert_apply(U8, &U8.every());
        }

        #[test]
        fn operations_match_the_reference_on_wide_types() {
            for ty in WIDE {
                assert_apply(ty, &ty.pool());
            }
        }
    }
}
