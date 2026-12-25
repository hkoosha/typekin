#[cfg(test)]
mod tests {
    use typekin_proof::internal::closure::{
        IntOp,
        Operand,
        OverflowPolicy,
    };

    use crate::domain::closure::{
        Closure,
        Rule,
        eval,
        evidenced,
    };
    use crate::domain::int::ResolvedDomain;
    use crate::domain::syntax::Domain;
    use crate::typ::integral::proof::{
        DEFAULT_WORK,
        MAX_WORK,
        op_closure,
    };
    use crate::zmachinery::forward::INT_TABLES;
    use crate::zmachinery::values::{
        Int,
        N,
        OPS,
        Width,
    };

    fn resolved(
        source: &str,
        subject: N,
    ) -> ResolvedDomain {
        let this = syn::parse_str::<Domain>(source);
        assert!(
            this.is_ok(),
            "{source}: {:?}",
            this.err().map(|it| it.to_string())
        );
        let resolved = this.unwrap().resolve(subject, false);
        assert!(
            resolved.is_ok(),
            "{source}: {:?}",
            resolved.err().map(|it| it.to_string())
        );
        return resolved.unwrap();
    }

    fn closure(
        source: &str,
        subject: N,
        op: IntOp,
        rhs: Operand,
        policy: OverflowPolicy,
    ) -> Closure {
        return resolved(source, subject).closure(
            op,
            rhs,
            policy,
            DEFAULT_WORK,
        );
    }

    fn int(value: i128) -> Int {
        return Int::from_sign_magnitude(value < 0, value.unsigned_abs());
    }

    // -------------------------------------------------------------------------
    // Evidence

    /// Every combination the prover asks has written evidence: each
    /// operator's closure question (`op_closure`, under every policy), with
    /// a raw or friend right-hand side beside a same-type one, and each
    /// integer forward's proof (every `core_*` group) with its right-hand
    /// side.
    #[test]
    fn evidence_covers_every_combination_the_prover_asks() {
        let mut asked = Vec::new();
        for spec in OPS {
            for policy in [
                OverflowPolicy::Checked,
                OverflowPolicy::Wrapping,
                OverflowPolicy::Saturating,
            ] {
                let Some((op, policy, rhs)) = op_closure(spec, policy)
                else {
                    continue;
                };
                asked.push((op, policy, rhs));
                if rhs == Operand::Valid {
                    asked.push((op, policy, Operand::Every));
                }
            }
        }
        for row in INT_TABLES.iter().flat_map(|it| it.rows()) {
            if let Some((op, policy)) = row.proof {
                asked.push((op, policy, row.rhs()));
            }
        }

        for (op, policy, rhs) in asked {
            assert!(
                evidenced(Rule::Intervals, op, policy, rhs),
                "{op:?} {policy:?} {rhs:?} has no written evidence"
            );
        }
    }

    // -------------------------------------------------------------------------
    // Eligibility

    #[test]
    fn interval_domain_is_eligible() {
        let source = "..=100";
        let closure = closure(
            source,
            N::U008,
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn union_domain_is_eligible() {
        let source = "..=1 | 254..";
        let closure = closure(
            source,
            N::U008,
            IntOp::BitOr,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn ne_atom_is_eligible() {
        let source = "100.. & !{150}";
        let closure = closure(
            source,
            N::U008,
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Saturating,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn ne_atom_leaves_a_hole_results_can_hit() {
        let source = "..=100 & !{50}";
        let closure = closure(
            source,
            N::U008,
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert!(
            matches!(
                closure,
                Closure::Refuted { result, .. } if result == int(50)
            ),
            "{source}: {closure:?}"
        );
    }

    #[test]
    fn divisible_atom_is_closed_under_checked_add() {
        let source = "mul(3)";
        let closure = closure(
            source,
            N::U008,
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn divisible_atom_is_closed_under_checked_mul() {
        let source = "mul(3)";
        let closure = closure(
            source,
            N::I016,
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn divisible_atom_is_not_closed_under_a_primitive_add() {
        let source = "mul(3)";
        let closure = closure(
            source,
            N::U008,
            IntOp::Add,
            Operand::Every,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: int(0),
                rhs: Some(int(1)),
                result: int(1),
                width: Width::W16,
                all_widths: true,
            },
            "{source}"
        );
    }

    #[test]
    fn power_of_two_multiples_survive_wrapping() {
        let source = "mul(4)";
        let closure = closure(
            source,
            N::U008,
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Wrapping,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn other_multiples_do_not_survive_wrapping() {
        let source = "mul(3)";
        let closure = closure(
            source,
            N::U008,
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Wrapping,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: int(3),
                rhs: Some(int(255)),
                result: int(2),
                width: Width::W16,
                all_widths: true,
            },
            "{source}"
        );
    }

    #[test]
    fn single_value_scales_the_modulus() {
        let source = "{2} | mul(4)";
        let closure = closure(
            source,
            N::U008,
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn negated_divisible_atom_is_eligible() {
        let source = "..=100 & !mul(3)";
        let closure = closure(
            source,
            N::U008,
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: int(1),
                rhs: Some(int(2)),
                result: int(3),
                width: Width::W16,
                all_widths: true,
            },
            "{source}"
        );
    }

    #[test]
    fn predicate_is_eligible() {
        let source = "is_positive";
        let closure = closure(
            source,
            N::I032,
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn lens_is_eligible() {
        let source = "abs in ..=1000";
        let closure = closure(
            source,
            N::I032,
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn lens_without_a_shape_is_ineligible() {
        let source = "count_ones in {1}";
        let closure = closure(
            source,
            N::U032,
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Ineligible(String::from("count_ones in {1}")),
            "{source}"
        );
    }

    #[test]
    fn lens_with_argument_renders_its_call() {
        let source = "rem_euclid(2000) in {3}";
        let closure = closure(
            source,
            N::U032,
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Ineligible(String::from("rem_euclid(2000) in {3}")),
            "{source}"
        );
    }

    #[test]
    fn atom_without_a_form_is_named_beside_one_with() {
        let source = "mul(3) & count_ones in {1}";
        let closure = closure(
            source,
            N::U032,
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Ineligible(String::from("count_ones in {1}")),
            "{source}"
        );
    }

    #[test]
    fn negated_group_is_eligible() {
        let source = "!(3..6)";
        let closure = closure(
            source,
            N::U032,
            IntOp::Shr,
            Operand::ShiftAmount,
            OverflowPolicy::Checked,
        );

        assert!(
            matches!(closure, Closure::Refuted { .. }),
            "{source}: {closure:?}"
        );
    }

    #[test]
    fn non_zero_storage_requirement_is_eligible() {
        let source = "..=100";
        let domain = syn::parse_str::<Domain>(source);
        assert!(domain.is_ok(), "{source}");
        let resolved = domain.unwrap().resolve(N::U008, true);
        assert!(resolved.is_ok(), "{source}");
        let closure = resolved.unwrap().closure(
            IntOp::Midpoint,
            Operand::Valid,
            OverflowPolicy::Checked,
            DEFAULT_WORK,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    // -------------------------------------------------------------------------
    // Proofs and refutations

    #[test]
    fn div_on_zero_based_interval_is_closed() {
        let source = "..=100";
        let closure = closure(
            source,
            N::U008,
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn div_by_primitive_on_zero_based_interval_is_closed() {
        let source = "..=100";
        let closure = closure(
            source,
            N::U008,
            IntOp::Div,
            Operand::Every,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn div_on_one_based_interval_is_not_closed() {
        let source = "1..=100";
        let closure = closure(
            source,
            N::U008,
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: int(1),
                rhs: Some(int(2)),
                result: int(0),
                width: Width::W16,
                all_widths: true,
            },
            "{source}"
        );
    }

    #[test]
    fn signed_div_on_symmetric_interval_is_closed() {
        let source = "-100..=100";
        let closure = closure(
            source,
            N::I008,
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn rem_on_zero_based_interval_is_closed() {
        let source = "..=100";
        let closure = closure(
            source,
            N::U008,
            IntOp::Rem,
            Operand::Every,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn checked_add_on_positive_is_closed() {
        let source = "1..";
        let closure = closure(
            source,
            N::U032,
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn wrapping_add_on_positive_is_not_closed() {
        let source = "1..";
        let closure = closure(
            source,
            N::U032,
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Wrapping,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: int(1),
                rhs: Some(int(u32::MAX as i128)),
                result: int(0),
                width: Width::W16,
                all_widths: true,
            },
            "{source}"
        );
    }

    #[test]
    fn saturating_add_on_lower_bounded_is_closed() {
        let source = "10..";
        let closure = closure(
            source,
            N::U008,
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Saturating,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn checked_mul_on_positive_is_closed() {
        let source = "1..";
        let closure = closure(
            source,
            N::U016,
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn bitor_on_power_of_two_mask_is_closed() {
        let source = "..=15";
        let closure = closure(
            source,
            N::U008,
            IntOp::BitOr,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn bitor_beyond_power_of_two_mask_is_not_closed() {
        let source = "..=16";
        let closure = closure(
            source,
            N::U008,
            IntOp::BitOr,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: int(1),
                rhs: Some(int(16)),
                result: int(17),
                width: Width::W16,
                all_widths: true,
            },
            "{source}"
        );
    }

    #[test]
    fn bitor_keeps_low_bits_clear() {
        let source = "mul(16)";
        let closure = closure(
            source,
            N::U008,
            IntOp::BitOr,
            Operand::Valid,
            OverflowPolicy::Wrapping,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn bitand_by_primitive_can_clear_every_bit() {
        let source = "mul(16) & 32..";
        let closure = closure(
            source,
            N::U008,
            IntOp::BitAnd,
            Operand::Every,
            OverflowPolicy::Wrapping,
        );

        assert!(
            matches!(closure, Closure::Refuted { result, .. } if result == int(0)),
            "{source}: {closure:?}"
        );
    }

    #[test]
    fn bitxor_keeps_even_values_even() {
        let source = "mul(2)";
        let closure = closure(
            source,
            N::I008,
            IntOp::BitXor,
            Operand::Valid,
            OverflowPolicy::Wrapping,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn shl_keeps_low_bits_clear() {
        let source = "mul(16)";
        let closure = closure(
            source,
            N::U008,
            IntOp::Shl,
            Operand::ShiftAmount,
            OverflowPolicy::Wrapping,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn shl_out_of_a_small_interval_is_not_closed() {
        let source = "..=15";
        let closure = closure(
            source,
            N::U008,
            IntOp::Shl,
            Operand::ShiftAmount,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: int(1),
                rhs: Some(int(4)),
                result: int(16),
                width: Width::W16,
                all_widths: true,
            },
            "{source}"
        );
    }

    #[test]
    fn shr_moves_low_bits_out_of_a_class() {
        let source = "..=15 & mul(4)";
        let closure = closure(
            source,
            N::U008,
            IntOp::Shr,
            Operand::ShiftAmount,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: int(4),
                rhs: Some(int(1)),
                result: int(2),
                width: Width::W16,
                all_widths: true,
            },
            "{source}"
        );
    }

    #[test]
    fn bitand_by_primitive_on_zero_based_interval_is_closed() {
        let source = "..=100";
        let closure = closure(
            source,
            N::U008,
            IntOp::BitAnd,
            Operand::Every,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn bitand_on_union_without_corner_counterexample_is_unknown() {
        let source = "..=10 | 20..=30";
        let closure = closure(
            source,
            N::U008,
            IntOp::BitAnd,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Unknown {
                lo: int(0),
                hi: int(30),
                width: Width::W16,
            },
            "{source}"
        );
    }

    #[test]
    fn shr_on_zero_based_interval_is_closed() {
        let source = "..=100";
        let closure = closure(
            source,
            N::U008,
            IntOp::Shr,
            Operand::ShiftAmount,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn unbounded_shr_on_positive_is_not_closed() {
        let source = "1..";
        let closure = closure(
            source,
            N::U008,
            IntOp::UnboundedShr,
            Operand::ShiftAmount,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: int(1),
                rhs: Some(int(1)),
                result: int(0),
                width: Width::W16,
                all_widths: true,
            },
            "{source}"
        );
    }

    #[test]
    fn neg_on_symmetric_interval_is_closed() {
        let source = "-100..=100";
        let closure = closure(
            source,
            N::I008,
            IntOp::Neg,
            Operand::Unary,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn wrapping_neg_keeps_min_valid() {
        let source = "..=-100 | 100..";
        let closure = closure(
            source,
            N::I008,
            IntOp::Neg,
            Operand::Unary,
            OverflowPolicy::Wrapping,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn wrapping_neg_on_unsigned_is_not_closed() {
        let source = "..=100";
        let closure = closure(
            source,
            N::U008,
            IntOp::Neg,
            Operand::Unary,
            OverflowPolicy::Wrapping,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: int(1),
                rhs: None,
                result: int(255),
                width: Width::W16,
                all_widths: true,
            },
            "{source}"
        );
    }

    #[test]
    fn not_on_symmetric_signed_interval_is_closed() {
        let source = "-100..=99";
        let closure = closure(
            source,
            N::I008,
            IntOp::Not,
            Operand::Unary,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn abs_on_symmetric_interval_is_closed() {
        let source = "-100..=100";
        let closure = closure(
            source,
            N::I008,
            IntOp::Abs,
            Operand::Unary,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn isqrt_on_zero_based_interval_is_closed() {
        let source = "..=1000";
        let closure = closure(
            source,
            N::U016,
            IntOp::Isqrt,
            Operand::Unary,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn midpoint_on_interval_is_closed() {
        let source = "10..=20";
        let closure = closure(
            source,
            N::U008,
            IntOp::Midpoint,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn midpoint_on_union_with_gap_is_not_closed() {
        let source = "..=10 | 20..=30";
        let closure = closure(
            source,
            N::U008,
            IntOp::Midpoint,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: int(0),
                rhs: Some(int(29)),
                result: int(14),
                width: Width::W16,
                all_widths: true,
            },
            "{source}"
        );
    }

    /// Zero and the values from 16 with every tenth one left out: 25
    /// pieces, whose products are 0 or overflow.
    const HOLED_HIGH: &str = "{0} | 16.. & !{20, 30, 40, 50, 60, 70, 80, 90, \
        100, 110, 120, 130, 140, 150, 160, 170, 180, 190, 200, 210, 220, 230, \
        240, 250}";

    #[test]
    fn domain_over_the_work_is_proven_by_widening() {
        let source = HOLED_HIGH;
        let closure = closure(
            source,
            N::U008,
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    /// The masks `2^k - 1` up to 1023: eleven points closed under `&`, of
    /// which widening to eight parts joins 0 to 7 into one interval.
    const MASKS: &str = "{0, 1, 3, 7, 15, 31, 63, 127, 255, 511, 1023}";

    #[test]
    fn widening_can_lose_a_proof() {
        let source = MASKS;
        let closure = closure(
            source,
            N::U016,
            IntOp::BitAnd,
            Operand::Valid,
            OverflowPolicy::Wrapping,
        );

        assert!(
            matches!(closure, Closure::Unknown { .. }),
            "{source}: {closure:?}"
        );
    }

    #[test]
    fn more_work_keeps_the_parts_apart() {
        let source = MASKS;
        let closure = resolved(source, N::U016).closure(
            IntOp::BitAnd,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            MAX_WORK,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn a_tighter_budget_does_not_inherit_the_precise_operands() {
        let domain = resolved(MASKS, N::U016);
        let analyze = |work| {
            return domain.closure(
                IntOp::BitAnd,
                Operand::Valid,
                OverflowPolicy::Wrapping,
                work,
            );
        };
        let precise = analyze(MAX_WORK);
        let widened = analyze(DEFAULT_WORK);

        assert_eq!(precise, Closure::Proven, "{MASKS}");
        assert!(matches!(widened, Closure::Unknown { .. }), "{widened:?}");
    }

    #[test]
    fn refutation_recomputes_outside_domain() {
        let source = "..=100";
        let domain = resolved(source, N::U008);
        let closure = domain.closure(
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Checked,
            DEFAULT_WORK,
        );
        let Closure::Refuted {
            lhs,
            rhs: Some(rhs),
            result,
            width,
            ..
        } = closure
        else {
            panic!("{source}: {closure:?}");
        };
        let recomputed =
            (lhs.magnitude() as u8).checked_add(rhs.magnitude() as u8);
        let contains = domain.contains(result, width);

        assert_eq!(
            recomputed.map(|it| int(it as i128)),
            Some(result),
            "{source}"
        );
        assert!(!contains, "{source}");
    }

    // -------------------------------------------------------------------------
    // Pointer widths and 128-bit extremes

    #[test]
    fn usize_domain_closed_only_at_64_bits_is_not_closed() {
        let source = "..=10 | 18446744073709551605..";
        let closure = closure(
            source,
            N::USIZ,
            IntOp::Not,
            Operand::Unary,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: int(0),
                rhs: None,
                result: int(65535),
                width: Width::W16,
                all_widths: false,
            },
            "{source}"
        );
    }

    #[test]
    fn u64_domain_closed_under_not_is_closed() {
        let source = "..=10 | 18446744073709551605..";
        let closure = closure(
            source,
            N::U064,
            IntOp::Not,
            Operand::Unary,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn u128_checked_mul_on_positive_is_closed() {
        let source = "1..";
        let closure = closure(
            source,
            N::U128,
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn u128_wrapping_add_on_positive_is_not_closed() {
        let source = "1..";
        let closure = closure(
            source,
            N::U128,
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Wrapping,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: int(1),
                rhs: Some(Int::NonNegative(u128::MAX)),
                result: int(0),
                width: Width::W16,
                all_widths: true,
            },
            "{source}"
        );
    }

    #[test]
    fn u128_saturating_mul_on_upper_half_is_closed() {
        let source = "170141183460469231731687303715884105728..";
        let closure = closure(
            source,
            N::U128,
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Saturating,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn u128_unbounded_shr_by_width_is_not_closed() {
        let source = "170141183460469231731687303715884105728..";
        let closure = closure(
            source,
            N::U128,
            IntOp::UnboundedShr,
            Operand::ShiftAmount,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: Int::NonNegative(1 << 127),
                rhs: Some(int(1)),
                result: Int::NonNegative(1 << 126),
                width: Width::W16,
                all_widths: true,
            },
            "{source}"
        );
    }

    #[test]
    fn i128_saturating_add_below_int_range_is_closed() {
        let source = "..=0";
        let closure = closure(
            source,
            N::I128,
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Saturating,
        );

        assert_eq!(closure, Closure::Proven, "{source}");
    }

    #[test]
    fn i128_checked_div_on_negative_is_not_closed() {
        let source = "..=-1";
        let closure = closure(
            source,
            N::I128,
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: int(i128::MIN),
                rhs: Some(int(i128::MIN)),
                result: int(1),
                width: Width::W16,
                all_widths: true,
            },
            "{source}"
        );
    }

    #[test]
    fn i128_wrapping_neg_on_negative_is_not_closed() {
        let source = "..=-1";
        let closure = closure(
            source,
            N::I128,
            IntOp::Neg,
            Operand::Unary,
            OverflowPolicy::Wrapping,
        );

        assert_eq!(
            closure,
            Closure::Refuted {
                lhs: int(i128::MIN + 1),
                rhs: None,
                result: int(i128::MAX),
                width: Width::W16,
                all_widths: true,
            },
            "{source}"
        );
    }

    #[test]
    fn i128_checked_mul_without_counterexample_is_unknown() {
        let source = "-170141183460469231731687303715884105727..";
        let closure = closure(
            source,
            N::I128,
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Checked,
        );

        assert_eq!(
            closure,
            Closure::Unknown {
                lo: int(i128::MIN),
                hi: int(i128::MAX),
                width: Width::W16,
            },
            "{source}"
        );
    }

    // -------------------------------------------------------------------------
    // Successor closure (`next`)

    #[test]
    fn interval_to_the_maximum_is_successor_closed() {
        let source = "1..";
        let domain = resolved(source, N::U064);

        assert!(domain.successor_closed(), "{source}");
    }

    #[test]
    fn bounded_interval_is_not_successor_closed() {
        let source = "1..=100";
        let domain = resolved(source, N::U064);

        assert!(!domain.successor_closed(), "{source}");
    }

    #[test]
    fn union_with_a_gap_is_not_successor_closed() {
        let source = "..=10 | 20..";
        let domain = resolved(source, N::I032);

        assert!(!domain.successor_closed(), "{source}");
    }

    #[test]
    fn usize_domain_bounded_at_64_bits_is_not_successor_closed() {
        let source = "..=4294967295";
        let domain = resolved(source, N::USIZ);

        assert!(!domain.successor_closed(), "{source}");
    }

    // -------------------------------------------------------------------------
    // Soundness against Rust's own operations: exhaustive over u8 and i8,
    // boundary samples over u128 and i128

    /// A primitive whose values are enumerated: every value for 8-bit types,
    /// boundary samples for 128-bit ones.
    trait Prim: Copy + std::fmt::Debug {
        const SUBJECT: N;
        /// Endpoints combined into every `lo..=hi` domain.
        const ENDPOINTS: &[&str];
        const UNIONS: &[&str];
        /// Holes, lenses, and periodic atoms: domains with an exact form.
        const SHAPED: &[&str];

        fn all() -> Vec<Self>;
        fn int(self) -> Int;
        fn of(value: Int) -> Self;
    }

    impl Prim for u8 {
        const SUBJECT: N = N::U008;
        const ENDPOINTS: &[&str] = &[
            "0",
            "1",
            "2",
            "3",
            "7",
            "8",
            "15",
            "16",
            "31",
            "32",
            "63",
            "64",
            "100",
            "127",
            "128",
            "200",
            "254",
            "255",
        ];
        const UNIONS: &[&str] = &[
            "..=10 | 20..=30",
            "..=1 | 254..",
            "1..=3 | 100..=200",
            "0..=0 | 8..=8 | 255..=255",
            "..=15 | 240..",
        ];
        const SHAPED: &[&str] = &[
            "..=100 & !{50}",
            "!{0}",
            "!{7, 128}",
            "!(10..20)",
            "is_power_of_two",
            "abs_diff(100) in ..=20",
            "div_euclid(10) in 2..=5",
            "isqrt !in {7}",
            "leading_zeros in 2..=4",
            "mul(3)",
            "mul(4)",
            "mul(4) & 10..=200",
            "..=100 & !mul(3)",
            "{2} | mul(4)",
            "rem_euclid(8) in {1, 5}",
        ];

        fn all() -> Vec<Self> {
            return (Self::MIN..=Self::MAX).collect();
        }

        fn int(self) -> Int {
            return Int::NonNegative(self as u128);
        }

        fn of(value: Int) -> Self {
            assert!(!value.is_negative(), "{value}");
            return value.magnitude() as Self;
        }
    }

    impl Prim for i8 {
        const SUBJECT: N = N::I008;
        const ENDPOINTS: &[&str] = &[
            "-128",
            "-127",
            "-100",
            "-65",
            "-64",
            "-8",
            "-2",
            "-1",
            "0",
            "1",
            "2",
            "7",
            "8",
            "63",
            "64",
            "100",
            "126",
            "127",
        ];
        const UNIONS: &[&str] = &[
            "..=-100 | 100..",
            "-10..=-5 | 5..=10",
            "-1..=1 | 50..=60",
            "..=-127 | 0..=0 | 127..",
            "-128..=-120 | -8..=7",
        ];
        const SHAPED: &[&str] = &[
            "-100..=100 & !{0}",
            "!{-128, 0}",
            "!(-10..10)",
            "abs in 3..=10",
            "abs !in {5}",
            "is_positive",
            "abs_diff(-100) in 50..",
            "div_euclid(10) in -5..=5",
            "mul(3)",
            "mul(4)",
            "-64..=64 & mul(8)",
            "!mul(2)",
            "{-3} | mul(6)",
        ];

        fn all() -> Vec<Self> {
            return (Self::MIN..=Self::MAX).collect();
        }

        fn int(self) -> Int {
            return Int::from_sign_magnitude(
                self < 0,
                self.unsigned_abs() as u128,
            );
        }

        fn of(value: Int) -> Self {
            let magnitude = value.magnitude() as u8;
            return match value.is_negative() {
                true => magnitude.wrapping_neg() as Self,
                false => magnitude as Self,
            };
        }
    }

    impl Prim for u128 {
        const SUBJECT: N = N::U128;
        const ENDPOINTS: &[&str] = &[
            "0",
            "1",
            "2",
            "255",
            "18446744073709551615",
            "18446744073709551616",
            "170141183460469231731687303715884105727",
            "170141183460469231731687303715884105728",
            "340282366920938463463374607431768211454",
            "340282366920938463463374607431768211455",
        ];
        const UNIONS: &[&str] = &[
            "..=1 | 340282366920938463463374607431768211454..",
            "..=255 | 18446744073709551616..=170141183460469231731687303715884105727",
        ];
        const SHAPED: &[&str] = &[
            "..=18446744073709551616 & !{255}",
            "leading_zeros in 1..=3",
        ];

        fn all() -> Vec<Self> {
            let mut values = Vec::new();
            for base in [
                0,
                1 << 8,
                1 << 64,
                1 << 126,
                1 << 127,
                Self::MAX / 3,
            ] {
                for offset in 0..=3 {
                    values.push(base.wrapping_add(offset));
                    values.push(base.wrapping_sub(offset));
                }
            }
            values.sort();
            values.dedup();
            return values;
        }

        fn int(self) -> Int {
            return Int::NonNegative(self);
        }

        fn of(value: Int) -> Self {
            assert!(!value.is_negative(), "{value}");
            return value.magnitude();
        }
    }

    impl Prim for i128 {
        const SUBJECT: N = N::I128;
        const ENDPOINTS: &[&str] = &[
            "-170141183460469231731687303715884105728",
            "-170141183460469231731687303715884105727",
            "-18446744073709551616",
            "-2",
            "-1",
            "0",
            "1",
            "2",
            "18446744073709551616",
            "170141183460469231731687303715884105726",
            "170141183460469231731687303715884105727",
        ];
        const UNIONS: &[&str] = &[
            "..=-18446744073709551616 | 18446744073709551616..",
            "-1..=1 | 170141183460469231731687303715884105727..",
        ];
        const SHAPED: &[&str] = &[
            "abs in ..=18446744073709551616",
            "!{0}",
        ];

        fn all() -> Vec<Self> {
            let mut values = Vec::new();
            for base in [
                0,
                1 << 8,
                1 << 64,
                1 << 125,
                Self::MAX,
                Self::MAX / 3,
            ] {
                for offset in 0..=3 {
                    for value in [
                        base.wrapping_add(offset),
                        base.wrapping_sub(offset),
                    ] {
                        values.push(value);
                        values.push(value.wrapping_neg());
                    }
                }
            }
            values.sort();
            values.dedup();
            return values;
        }

        fn int(self) -> Int {
            return Int::from_sign_magnitude(self < 0, self.unsigned_abs());
        }

        fn of(value: Int) -> Self {
            let magnitude = value.magnitude() as Self;
            return match value.is_negative() {
                true => magnitude.wrapping_neg(),
                false => magnitude,
            };
        }
    }

    struct Case {
        source: String,
        domain: ResolvedDomain,
    }

    impl Case {
        fn valid(
            &self,
            value: Int,
        ) -> bool {
            return self.domain.contains(value, Width::W64);
        }
    }

    /// Every `lo..=hi` over the endpoints except the full range, unions, and
    /// shaped domains.
    fn cases<T: Prim>() -> Vec<Case> {
        let endpoints = T::ENDPOINTS;
        let mut sources = Vec::new();
        for (low, lo) in endpoints.iter().enumerate() {
            for (high, hi) in endpoints.iter().enumerate() {
                let full = low == 0 && high == endpoints.len() - 1;
                if low <= high && !full {
                    sources.push(format!("{lo}..={hi}"));
                }
            }
        }
        sources.extend(T::UNIONS.iter().map(|it| it.to_string()));
        sources.extend(T::SHAPED.iter().map(|it| it.to_string()));

        return sources
            .into_iter()
            .map(|source| {
                let domain = resolved(&source, T::SUBJECT);
                return Case { source, domain };
            })
            .collect();
    }

    fn shift_amounts() -> Vec<u32> {
        return (0..=300).chain([u32::MAX]).collect();
    }

    /// Whenever `closure` proves the operation, every result of valid
    /// operands is valid; a refutation is a real invalid result.
    fn assert_sound<T: Prim>(
        op: IntOp,
        rhs: Operand,
        policy: OverflowPolicy,
        rhs_values: Vec<Option<Int>>,
        real: impl Fn(T, Option<Int>) -> Option<T>,
    ) {
        for case in cases::<T>() {
            let source = &case.source;
            let lhs_values = T::all()
                .into_iter()
                .filter(|it| case.valid(it.int()))
                .collect::<Vec<_>>();
            let rhs_values = rhs_values
                .iter()
                .filter(|it| rhs != Operand::Valid || case.valid(it.unwrap()))
                .collect::<Vec<_>>();
            let closure = case.domain.closure(op, rhs, policy, DEFAULT_WORK);
            match closure {
                Closure::Proven => {
                    for a in &lhs_values {
                        for b in &rhs_values {
                            let Some(result) = real(*a, **b)
                            else {
                                continue;
                            };
                            let valid = case.valid(result.int());

                            assert!(
                                valid,
                                "{source}: {a:?} {op:?} {b:?} = {result:?} is proven valid"
                            );
                        }
                    }
                }
                Closure::Refuted {
                    lhs,
                    rhs: amount,
                    result,
                    all_widths,
                    ..
                } => {
                    let produced = real(T::of(lhs), amount);
                    let rhs_valid = match (rhs, amount) {
                        (Operand::Valid, Some(it)) => case.valid(it),
                        (Operand::Every, Some(_)) => true,
                        (Operand::ShiftAmount, Some(it)) => !it.is_negative(),
                        (Operand::Unary, None) => true,
                        _ => false,
                    };

                    assert!(case.valid(lhs), "{source}: {lhs} is valid");
                    assert!(
                        rhs_valid,
                        "{source}: {amount:?} is a valid operand"
                    );
                    assert_eq!(
                        produced.map(T::int),
                        Some(result),
                        "{source}: {lhs} {op:?} {amount:?}"
                    );
                    assert!(
                        !case.valid(result),
                        "{source}: {result} is invalid"
                    );
                    assert!(
                        all_widths,
                        "{source}: a fixed-width counterexample applies at every width"
                    );
                }
                Closure::Unknown { .. } => {}
                Closure::Ineligible(atom) => {
                    panic!("{source}: ineligible at {atom}")
                }
            }
        }
    }

    fn assert_binary_sound<T: Prim>(
        op: IntOp,
        rhs: Operand,
        policy: OverflowPolicy,
        real: impl Fn(T, T) -> Option<T>,
    ) {
        let rhs_values =
            T::all().into_iter().map(|it| Some(it.int())).collect();
        assert_sound(op, rhs, policy, rhs_values, |a, b| {
            real(a, T::of(b.unwrap()))
        });
    }

    fn assert_shift_sound<T: Prim>(
        op: IntOp,
        policy: OverflowPolicy,
        real: impl Fn(T, u32) -> Option<T>,
    ) {
        let rhs_values = shift_amounts()
            .into_iter()
            .map(|it| Some(Int::NonNegative(it as u128)))
            .collect();
        assert_sound(op, Operand::ShiftAmount, policy, rhs_values, |a, b| {
            return real(a, b.unwrap().magnitude() as u32);
        });
    }

    fn assert_unary_sound<T: Prim>(
        op: IntOp,
        policy: OverflowPolicy,
        real: impl Fn(T) -> Option<T>,
    ) {
        assert_sound(op, Operand::Unary, policy, vec![None], |a, _| real(a));
    }

    /// `eval` agrees with Rust on every enumerated operand pair.
    fn assert_eval<T: Prim>(
        op: IntOp,
        policy: OverflowPolicy,
        rhs_values: Vec<Option<Int>>,
        real: impl Fn(T, Option<Int>) -> Option<T>,
    ) {
        for a in T::all() {
            for b in &rhs_values {
                let expected = real(a, *b).map(T::int);
                let ty = T::SUBJECT.at(Width::W64);
                let actual = eval(op, policy, ty, a.int(), *b);

                assert_eq!(
                    actual, expected,
                    "{a:?} {op:?} {b:?} under {policy:?}"
                );
            }
        }
    }

    fn assert_binary_eval<T: Prim>(
        op: IntOp,
        policy: OverflowPolicy,
        real: impl Fn(T, T) -> Option<T>,
    ) {
        let rhs_values =
            T::all().into_iter().map(|it| Some(it.int())).collect();
        assert_eval(op, policy, rhs_values, |a, b| real(a, T::of(b.unwrap())));
    }

    fn assert_shift_eval<T: Prim>(
        op: IntOp,
        policy: OverflowPolicy,
        real: impl Fn(T, u32) -> Option<T>,
    ) {
        let rhs_values = shift_amounts()
            .into_iter()
            .map(|it| Some(Int::NonNegative(it as u128)))
            .collect();
        assert_eval(op, policy, rhs_values, |a, b| {
            real(a, b.unwrap().magnitude() as u32)
        });
    }

    fn assert_unary_eval<T: Prim>(
        op: IntOp,
        policy: OverflowPolicy,
        real: impl Fn(T) -> Option<T>,
    ) {
        assert_eval(op, policy, vec![None], |a, _| real(a));
    }

    /// Whenever `successor_closed` holds, every valid value below the
    /// maximum has a valid successor; some case holds it.
    fn assert_successor_sound<T: Prim>() {
        let max = T::SUBJECT.at(Width::W64).max;
        let mut closed = 0;
        for case in cases::<T>() {
            if !case.domain.successor_closed() {
                continue;
            }
            closed += 1;
            for value in T::all().into_iter().map(T::int) {
                let Some(next) = value.successor().filter(|it| *it <= max)
                else {
                    continue;
                };
                let source = &case.source;

                assert!(
                    !case.valid(value) || case.valid(next),
                    "{source}: {value} + 1 is proven valid"
                );
            }
        }
        assert!(closed > 0, "no case is successor closed");
    }

    #[test]
    fn u8_successor_closure_is_sound() {
        assert_successor_sound::<u8>();
    }

    #[test]
    fn i8_successor_closure_is_sound() {
        assert_successor_sound::<i8>();
    }

    // -------------------------------------------------------------------------
    // u8: soundness

    #[test]
    fn u8_checked_add_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_add(b),
        );
    }

    #[test]
    fn u8_checked_add_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_add(b),
        );
    }

    #[test]
    fn u8_wrapping_add_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a.wrapping_add(b)),
        );
    }

    #[test]
    fn u8_wrapping_add_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a.wrapping_add(b)),
        );
    }

    #[test]
    fn u8_saturating_add_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: u8, b| Some(a.saturating_add(b)),
        );
    }

    #[test]
    fn u8_saturating_add_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: u8, b| Some(a.saturating_add(b)),
        );
    }

    #[test]
    fn u8_checked_sub_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_sub(b),
        );
    }

    #[test]
    fn u8_checked_sub_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_sub(b),
        );
    }

    #[test]
    fn u8_wrapping_sub_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a.wrapping_sub(b)),
        );
    }

    #[test]
    fn u8_wrapping_sub_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a.wrapping_sub(b)),
        );
    }

    #[test]
    fn u8_saturating_sub_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: u8, b| Some(a.saturating_sub(b)),
        );
    }

    #[test]
    fn u8_saturating_sub_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: u8, b| Some(a.saturating_sub(b)),
        );
    }

    #[test]
    fn u8_checked_mul_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_mul(b),
        );
    }

    #[test]
    fn u8_checked_mul_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_mul(b),
        );
    }

    #[test]
    fn u8_wrapping_mul_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a.wrapping_mul(b)),
        );
    }

    #[test]
    fn u8_wrapping_mul_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a.wrapping_mul(b)),
        );
    }

    #[test]
    fn u8_saturating_mul_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: u8, b| Some(a.saturating_mul(b)),
        );
    }

    #[test]
    fn u8_saturating_mul_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: u8, b| Some(a.saturating_mul(b)),
        );
    }

    #[test]
    fn u8_checked_div_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_div(b),
        );
    }

    #[test]
    fn u8_checked_div_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_div(b),
        );
    }

    #[test]
    fn u8_wrapping_div_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u8, b| (b != 0).then(|| a.wrapping_div(b)),
        );
    }

    #[test]
    fn u8_wrapping_div_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u8, b| (b != 0).then(|| a.wrapping_div(b)),
        );
    }

    #[test]
    fn u8_saturating_div_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: u8, b| (b != 0).then(|| a.saturating_div(b)),
        );
    }

    #[test]
    fn u8_saturating_div_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: u8, b| (b != 0).then(|| a.saturating_div(b)),
        );
    }

    #[test]
    fn u8_checked_rem_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_rem(b),
        );
    }

    #[test]
    fn u8_checked_rem_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_rem(b),
        );
    }

    #[test]
    fn u8_wrapping_rem_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u8, b| (b != 0).then(|| a.wrapping_rem(b)),
        );
    }

    #[test]
    fn u8_wrapping_rem_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u8, b| (b != 0).then(|| a.wrapping_rem(b)),
        );
    }

    #[test]
    fn u8_checked_div_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_div_euclid(b),
        );
    }

    #[test]
    fn u8_checked_div_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_div_euclid(b),
        );
    }

    #[test]
    fn u8_wrapping_div_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u8, b| (b != 0).then(|| a.wrapping_div_euclid(b)),
        );
    }

    #[test]
    fn u8_wrapping_div_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u8, b| (b != 0).then(|| a.wrapping_div_euclid(b)),
        );
    }

    #[test]
    fn u8_checked_rem_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_rem_euclid(b),
        );
    }

    #[test]
    fn u8_checked_rem_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_rem_euclid(b),
        );
    }

    #[test]
    fn u8_wrapping_rem_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u8, b| (b != 0).then(|| a.wrapping_rem_euclid(b)),
        );
    }

    #[test]
    fn u8_wrapping_rem_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u8, b| (b != 0).then(|| a.wrapping_rem_euclid(b)),
        );
    }

    #[test]
    fn u8_checked_bit_and_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u8, b| Some(a & b),
        );
    }

    #[test]
    fn u8_checked_bit_and_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u8, b| Some(a & b),
        );
    }

    #[test]
    fn u8_wrapping_bit_and_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a & b),
        );
    }

    #[test]
    fn u8_wrapping_bit_and_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a & b),
        );
    }

    #[test]
    fn u8_checked_bit_or_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u8, b| Some(a | b),
        );
    }

    #[test]
    fn u8_checked_bit_or_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u8, b| Some(a | b),
        );
    }

    #[test]
    fn u8_wrapping_bit_or_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a | b),
        );
    }

    #[test]
    fn u8_wrapping_bit_or_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a | b),
        );
    }

    #[test]
    fn u8_checked_bit_xor_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u8, b| Some(a ^ b),
        );
    }

    #[test]
    fn u8_checked_bit_xor_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u8, b| Some(a ^ b),
        );
    }

    #[test]
    fn u8_wrapping_bit_xor_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a ^ b),
        );
    }

    #[test]
    fn u8_wrapping_bit_xor_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a ^ b),
        );
    }

    #[test]
    fn u8_checked_midpoint_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u8, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn u8_checked_midpoint_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u8, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn u8_wrapping_midpoint_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn u8_wrapping_midpoint_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn u8_checked_shr_amount_is_sound() {
        assert_shift_sound(IntOp::Shr, OverflowPolicy::Checked, |a: u8, s| {
            a.checked_shr(s)
        });
    }

    #[test]
    fn u8_wrapping_shr_amount_is_sound() {
        assert_shift_sound(IntOp::Shr, OverflowPolicy::Wrapping, |a: u8, s| {
            Some(a.wrapping_shr(s))
        });
    }

    #[test]
    fn u8_checked_unbounded_shr_amount_is_sound() {
        assert_shift_sound(
            IntOp::UnboundedShr,
            OverflowPolicy::Checked,
            |a: u8, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn u8_wrapping_unbounded_shr_amount_is_sound() {
        assert_shift_sound(
            IntOp::UnboundedShr,
            OverflowPolicy::Wrapping,
            |a: u8, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn u8_checked_shl_amount_is_sound() {
        assert_shift_sound(IntOp::Shl, OverflowPolicy::Checked, |a: u8, s| {
            a.checked_shl(s)
        });
    }

    #[test]
    fn u8_wrapping_shl_amount_is_sound() {
        assert_shift_sound(IntOp::Shl, OverflowPolicy::Wrapping, |a: u8, s| {
            Some(a.wrapping_shl(s))
        });
    }

    #[test]
    fn u8_unbounded_shl_amount_is_sound() {
        assert_shift_sound(
            IntOp::UnboundedShl,
            OverflowPolicy::Checked,
            |a: u8, s| Some(a.unbounded_shl(s)),
        );
    }

    #[test]
    fn u8_eval_matches_checked_shl() {
        assert_shift_eval(IntOp::Shl, OverflowPolicy::Checked, |a: u8, s| {
            a.checked_shl(s)
        });
    }

    #[test]
    fn u8_eval_matches_wrapping_shl() {
        assert_shift_eval(IntOp::Shl, OverflowPolicy::Wrapping, |a: u8, s| {
            Some(a.wrapping_shl(s))
        });
    }

    #[test]
    fn u8_eval_matches_unbounded_shl() {
        assert_shift_eval(
            IntOp::UnboundedShl,
            OverflowPolicy::Checked,
            |a: u8, s| Some(a.unbounded_shl(s)),
        );
    }

    #[test]
    fn u8_checked_neg_is_sound() {
        assert_unary_sound(IntOp::Neg, OverflowPolicy::Checked, |a: u8| {
            a.checked_neg()
        });
    }

    #[test]
    fn u8_wrapping_neg_is_sound() {
        assert_unary_sound(IntOp::Neg, OverflowPolicy::Wrapping, |a: u8| {
            Some(a.wrapping_neg())
        });
    }

    #[test]
    fn u8_checked_not_is_sound() {
        assert_unary_sound(IntOp::Not, OverflowPolicy::Checked, |a: u8| {
            Some(!a)
        });
    }

    #[test]
    fn u8_wrapping_not_is_sound() {
        assert_unary_sound(IntOp::Not, OverflowPolicy::Wrapping, |a: u8| {
            Some(!a)
        });
    }

    #[test]
    fn u8_checked_isqrt_is_sound() {
        assert_unary_sound(IntOp::Isqrt, OverflowPolicy::Checked, |a: u8| {
            Some(a.isqrt())
        });
    }

    // -------------------------------------------------------------------------
    // u8: eval

    #[test]
    fn u8_eval_matches_checked_add() {
        assert_binary_eval(IntOp::Add, OverflowPolicy::Checked, |a: u8, b| {
            a.checked_add(b)
        });
    }

    #[test]
    fn u8_eval_matches_wrapping_add() {
        assert_binary_eval(IntOp::Add, OverflowPolicy::Wrapping, |a: u8, b| {
            Some(a.wrapping_add(b))
        });
    }

    #[test]
    fn u8_eval_matches_saturating_add() {
        assert_binary_eval(
            IntOp::Add,
            OverflowPolicy::Saturating,
            |a: u8, b| Some(a.saturating_add(b)),
        );
    }

    #[test]
    fn u8_eval_matches_checked_sub() {
        assert_binary_eval(IntOp::Sub, OverflowPolicy::Checked, |a: u8, b| {
            a.checked_sub(b)
        });
    }

    #[test]
    fn u8_eval_matches_wrapping_sub() {
        assert_binary_eval(IntOp::Sub, OverflowPolicy::Wrapping, |a: u8, b| {
            Some(a.wrapping_sub(b))
        });
    }

    #[test]
    fn u8_eval_matches_saturating_sub() {
        assert_binary_eval(
            IntOp::Sub,
            OverflowPolicy::Saturating,
            |a: u8, b| Some(a.saturating_sub(b)),
        );
    }

    #[test]
    fn u8_eval_matches_checked_mul() {
        assert_binary_eval(IntOp::Mul, OverflowPolicy::Checked, |a: u8, b| {
            a.checked_mul(b)
        });
    }

    #[test]
    fn u8_eval_matches_wrapping_mul() {
        assert_binary_eval(IntOp::Mul, OverflowPolicy::Wrapping, |a: u8, b| {
            Some(a.wrapping_mul(b))
        });
    }

    #[test]
    fn u8_eval_matches_saturating_mul() {
        assert_binary_eval(
            IntOp::Mul,
            OverflowPolicy::Saturating,
            |a: u8, b| Some(a.saturating_mul(b)),
        );
    }

    #[test]
    fn u8_eval_matches_checked_div() {
        assert_binary_eval(IntOp::Div, OverflowPolicy::Checked, |a: u8, b| {
            a.checked_div(b)
        });
    }

    #[test]
    fn u8_eval_matches_wrapping_div() {
        assert_binary_eval(IntOp::Div, OverflowPolicy::Wrapping, |a: u8, b| {
            (b != 0).then(|| a.wrapping_div(b))
        });
    }

    #[test]
    fn u8_eval_matches_saturating_div() {
        assert_binary_eval(
            IntOp::Div,
            OverflowPolicy::Saturating,
            |a: u8, b| (b != 0).then(|| a.saturating_div(b)),
        );
    }

    #[test]
    fn u8_eval_matches_checked_rem() {
        assert_binary_eval(IntOp::Rem, OverflowPolicy::Checked, |a: u8, b| {
            a.checked_rem(b)
        });
    }

    #[test]
    fn u8_eval_matches_wrapping_rem() {
        assert_binary_eval(IntOp::Rem, OverflowPolicy::Wrapping, |a: u8, b| {
            (b != 0).then(|| a.wrapping_rem(b))
        });
    }

    #[test]
    fn u8_eval_matches_checked_div_euclid() {
        assert_binary_eval(
            IntOp::DivEuclid,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_div_euclid(b),
        );
    }

    #[test]
    fn u8_eval_matches_wrapping_div_euclid() {
        assert_binary_eval(
            IntOp::DivEuclid,
            OverflowPolicy::Wrapping,
            |a: u8, b| (b != 0).then(|| a.wrapping_div_euclid(b)),
        );
    }

    #[test]
    fn u8_eval_matches_checked_rem_euclid() {
        assert_binary_eval(
            IntOp::RemEuclid,
            OverflowPolicy::Checked,
            |a: u8, b| a.checked_rem_euclid(b),
        );
    }

    #[test]
    fn u8_eval_matches_wrapping_rem_euclid() {
        assert_binary_eval(
            IntOp::RemEuclid,
            OverflowPolicy::Wrapping,
            |a: u8, b| (b != 0).then(|| a.wrapping_rem_euclid(b)),
        );
    }

    #[test]
    fn u8_eval_matches_checked_bit_and() {
        assert_binary_eval(
            IntOp::BitAnd,
            OverflowPolicy::Checked,
            |a: u8, b| Some(a & b),
        );
    }

    #[test]
    fn u8_eval_matches_wrapping_bit_and() {
        assert_binary_eval(
            IntOp::BitAnd,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a & b),
        );
    }

    #[test]
    fn u8_eval_matches_checked_bit_or() {
        assert_binary_eval(
            IntOp::BitOr,
            OverflowPolicy::Checked,
            |a: u8, b| Some(a | b),
        );
    }

    #[test]
    fn u8_eval_matches_wrapping_bit_or() {
        assert_binary_eval(
            IntOp::BitOr,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a | b),
        );
    }

    #[test]
    fn u8_eval_matches_checked_bit_xor() {
        assert_binary_eval(
            IntOp::BitXor,
            OverflowPolicy::Checked,
            |a: u8, b| Some(a ^ b),
        );
    }

    #[test]
    fn u8_eval_matches_wrapping_bit_xor() {
        assert_binary_eval(
            IntOp::BitXor,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a ^ b),
        );
    }

    #[test]
    fn u8_eval_matches_checked_midpoint() {
        assert_binary_eval(
            IntOp::Midpoint,
            OverflowPolicy::Checked,
            |a: u8, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn u8_eval_matches_wrapping_midpoint() {
        assert_binary_eval(
            IntOp::Midpoint,
            OverflowPolicy::Wrapping,
            |a: u8, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn u8_eval_matches_checked_shr() {
        assert_shift_eval(IntOp::Shr, OverflowPolicy::Checked, |a: u8, s| {
            a.checked_shr(s)
        });
    }

    #[test]
    fn u8_eval_matches_wrapping_shr() {
        assert_shift_eval(IntOp::Shr, OverflowPolicy::Wrapping, |a: u8, s| {
            Some(a.wrapping_shr(s))
        });
    }

    #[test]
    fn u8_eval_matches_checked_unbounded_shr() {
        assert_shift_eval(
            IntOp::UnboundedShr,
            OverflowPolicy::Checked,
            |a: u8, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn u8_eval_matches_wrapping_unbounded_shr() {
        assert_shift_eval(
            IntOp::UnboundedShr,
            OverflowPolicy::Wrapping,
            |a: u8, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn u8_eval_matches_checked_neg() {
        assert_unary_eval(IntOp::Neg, OverflowPolicy::Checked, |a: u8| {
            a.checked_neg()
        });
    }

    #[test]
    fn u8_eval_matches_wrapping_neg() {
        assert_unary_eval(IntOp::Neg, OverflowPolicy::Wrapping, |a: u8| {
            Some(a.wrapping_neg())
        });
    }

    #[test]
    fn u8_eval_matches_checked_not() {
        assert_unary_eval(IntOp::Not, OverflowPolicy::Checked, |a: u8| {
            Some(!a)
        });
    }

    #[test]
    fn u8_eval_matches_wrapping_not() {
        assert_unary_eval(IntOp::Not, OverflowPolicy::Wrapping, |a: u8| {
            Some(!a)
        });
    }

    #[test]
    fn u8_eval_matches_checked_isqrt() {
        assert_unary_eval(IntOp::Isqrt, OverflowPolicy::Checked, |a: u8| {
            Some(a.isqrt())
        });
    }

    // -------------------------------------------------------------------------
    // i8: soundness

    #[test]
    fn i8_checked_add_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_add(b),
        );
    }

    #[test]
    fn i8_checked_add_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_add(b),
        );
    }

    #[test]
    fn i8_wrapping_add_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a.wrapping_add(b)),
        );
    }

    #[test]
    fn i8_wrapping_add_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a.wrapping_add(b)),
        );
    }

    #[test]
    fn i8_saturating_add_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: i8, b| Some(a.saturating_add(b)),
        );
    }

    #[test]
    fn i8_saturating_add_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: i8, b| Some(a.saturating_add(b)),
        );
    }

    #[test]
    fn i8_checked_sub_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_sub(b),
        );
    }

    #[test]
    fn i8_checked_sub_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_sub(b),
        );
    }

    #[test]
    fn i8_wrapping_sub_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a.wrapping_sub(b)),
        );
    }

    #[test]
    fn i8_wrapping_sub_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a.wrapping_sub(b)),
        );
    }

    #[test]
    fn i8_saturating_sub_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: i8, b| Some(a.saturating_sub(b)),
        );
    }

    #[test]
    fn i8_saturating_sub_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: i8, b| Some(a.saturating_sub(b)),
        );
    }

    #[test]
    fn i8_checked_mul_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_mul(b),
        );
    }

    #[test]
    fn i8_checked_mul_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_mul(b),
        );
    }

    #[test]
    fn i8_wrapping_mul_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a.wrapping_mul(b)),
        );
    }

    #[test]
    fn i8_wrapping_mul_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a.wrapping_mul(b)),
        );
    }

    #[test]
    fn i8_saturating_mul_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: i8, b| Some(a.saturating_mul(b)),
        );
    }

    #[test]
    fn i8_saturating_mul_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: i8, b| Some(a.saturating_mul(b)),
        );
    }

    #[test]
    fn i8_checked_div_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_div(b),
        );
    }

    #[test]
    fn i8_checked_div_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_div(b),
        );
    }

    #[test]
    fn i8_wrapping_div_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i8, b| (b != 0).then(|| a.wrapping_div(b)),
        );
    }

    #[test]
    fn i8_wrapping_div_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i8, b| (b != 0).then(|| a.wrapping_div(b)),
        );
    }

    #[test]
    fn i8_saturating_div_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: i8, b| (b != 0).then(|| a.saturating_div(b)),
        );
    }

    #[test]
    fn i8_saturating_div_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: i8, b| (b != 0).then(|| a.saturating_div(b)),
        );
    }

    #[test]
    fn i8_checked_rem_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_rem(b),
        );
    }

    #[test]
    fn i8_checked_rem_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_rem(b),
        );
    }

    #[test]
    fn i8_wrapping_rem_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i8, b| (b != 0).then(|| a.wrapping_rem(b)),
        );
    }

    #[test]
    fn i8_wrapping_rem_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i8, b| (b != 0).then(|| a.wrapping_rem(b)),
        );
    }

    #[test]
    fn i8_checked_div_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_div_euclid(b),
        );
    }

    #[test]
    fn i8_checked_div_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_div_euclid(b),
        );
    }

    #[test]
    fn i8_wrapping_div_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i8, b| (b != 0).then(|| a.wrapping_div_euclid(b)),
        );
    }

    #[test]
    fn i8_wrapping_div_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i8, b| (b != 0).then(|| a.wrapping_div_euclid(b)),
        );
    }

    #[test]
    fn i8_checked_rem_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_rem_euclid(b),
        );
    }

    #[test]
    fn i8_checked_rem_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_rem_euclid(b),
        );
    }

    #[test]
    fn i8_wrapping_rem_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i8, b| (b != 0).then(|| a.wrapping_rem_euclid(b)),
        );
    }

    #[test]
    fn i8_wrapping_rem_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i8, b| (b != 0).then(|| a.wrapping_rem_euclid(b)),
        );
    }

    #[test]
    fn i8_checked_bit_and_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i8, b| Some(a & b),
        );
    }

    #[test]
    fn i8_checked_bit_and_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i8, b| Some(a & b),
        );
    }

    #[test]
    fn i8_wrapping_bit_and_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a & b),
        );
    }

    #[test]
    fn i8_wrapping_bit_and_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a & b),
        );
    }

    #[test]
    fn i8_checked_bit_or_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i8, b| Some(a | b),
        );
    }

    #[test]
    fn i8_checked_bit_or_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i8, b| Some(a | b),
        );
    }

    #[test]
    fn i8_wrapping_bit_or_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a | b),
        );
    }

    #[test]
    fn i8_wrapping_bit_or_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a | b),
        );
    }

    #[test]
    fn i8_checked_bit_xor_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i8, b| Some(a ^ b),
        );
    }

    #[test]
    fn i8_checked_bit_xor_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i8, b| Some(a ^ b),
        );
    }

    #[test]
    fn i8_wrapping_bit_xor_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a ^ b),
        );
    }

    #[test]
    fn i8_wrapping_bit_xor_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a ^ b),
        );
    }

    #[test]
    fn i8_checked_midpoint_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i8, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn i8_checked_midpoint_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i8, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn i8_wrapping_midpoint_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn i8_wrapping_midpoint_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn i8_checked_shr_amount_is_sound() {
        assert_shift_sound(IntOp::Shr, OverflowPolicy::Checked, |a: i8, s| {
            a.checked_shr(s)
        });
    }

    #[test]
    fn i8_wrapping_shr_amount_is_sound() {
        assert_shift_sound(IntOp::Shr, OverflowPolicy::Wrapping, |a: i8, s| {
            Some(a.wrapping_shr(s))
        });
    }

    #[test]
    fn i8_checked_unbounded_shr_amount_is_sound() {
        assert_shift_sound(
            IntOp::UnboundedShr,
            OverflowPolicy::Checked,
            |a: i8, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn i8_wrapping_unbounded_shr_amount_is_sound() {
        assert_shift_sound(
            IntOp::UnboundedShr,
            OverflowPolicy::Wrapping,
            |a: i8, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn i8_checked_shl_amount_is_sound() {
        assert_shift_sound(IntOp::Shl, OverflowPolicy::Checked, |a: i8, s| {
            a.checked_shl(s)
        });
    }

    #[test]
    fn i8_wrapping_shl_amount_is_sound() {
        assert_shift_sound(IntOp::Shl, OverflowPolicy::Wrapping, |a: i8, s| {
            Some(a.wrapping_shl(s))
        });
    }

    #[test]
    fn i8_unbounded_shl_amount_is_sound() {
        assert_shift_sound(
            IntOp::UnboundedShl,
            OverflowPolicy::Checked,
            |a: i8, s| Some(a.unbounded_shl(s)),
        );
    }

    #[test]
    fn i8_eval_matches_checked_shl() {
        assert_shift_eval(IntOp::Shl, OverflowPolicy::Checked, |a: i8, s| {
            a.checked_shl(s)
        });
    }

    #[test]
    fn i8_eval_matches_wrapping_shl() {
        assert_shift_eval(IntOp::Shl, OverflowPolicy::Wrapping, |a: i8, s| {
            Some(a.wrapping_shl(s))
        });
    }

    #[test]
    fn i8_eval_matches_unbounded_shl() {
        assert_shift_eval(
            IntOp::UnboundedShl,
            OverflowPolicy::Checked,
            |a: i8, s| Some(a.unbounded_shl(s)),
        );
    }

    #[test]
    fn i8_checked_neg_is_sound() {
        assert_unary_sound(IntOp::Neg, OverflowPolicy::Checked, |a: i8| {
            a.checked_neg()
        });
    }

    #[test]
    fn i8_wrapping_neg_is_sound() {
        assert_unary_sound(IntOp::Neg, OverflowPolicy::Wrapping, |a: i8| {
            Some(a.wrapping_neg())
        });
    }

    #[test]
    fn i8_checked_not_is_sound() {
        assert_unary_sound(IntOp::Not, OverflowPolicy::Checked, |a: i8| {
            Some(!a)
        });
    }

    #[test]
    fn i8_wrapping_not_is_sound() {
        assert_unary_sound(IntOp::Not, OverflowPolicy::Wrapping, |a: i8| {
            Some(!a)
        });
    }

    #[test]
    fn i8_saturating_neg_is_sound() {
        assert_unary_sound(IntOp::Neg, OverflowPolicy::Saturating, |a: i8| {
            Some(a.saturating_neg())
        });
    }

    #[test]
    fn i8_checked_abs_is_sound() {
        assert_unary_sound(IntOp::Abs, OverflowPolicy::Checked, |a: i8| {
            a.checked_abs()
        });
    }

    #[test]
    fn i8_wrapping_abs_is_sound() {
        assert_unary_sound(IntOp::Abs, OverflowPolicy::Wrapping, |a: i8| {
            Some(a.wrapping_abs())
        });
    }

    #[test]
    fn i8_saturating_abs_is_sound() {
        assert_unary_sound(IntOp::Abs, OverflowPolicy::Saturating, |a: i8| {
            Some(a.saturating_abs())
        });
    }

    #[test]
    fn i8_checked_isqrt_is_sound() {
        assert_unary_sound(IntOp::Isqrt, OverflowPolicy::Checked, |a: i8| {
            a.checked_isqrt()
        });
    }

    // -------------------------------------------------------------------------
    // i8: eval

    #[test]
    fn i8_eval_matches_checked_add() {
        assert_binary_eval(IntOp::Add, OverflowPolicy::Checked, |a: i8, b| {
            a.checked_add(b)
        });
    }

    #[test]
    fn i8_eval_matches_wrapping_add() {
        assert_binary_eval(IntOp::Add, OverflowPolicy::Wrapping, |a: i8, b| {
            Some(a.wrapping_add(b))
        });
    }

    #[test]
    fn i8_eval_matches_saturating_add() {
        assert_binary_eval(
            IntOp::Add,
            OverflowPolicy::Saturating,
            |a: i8, b| Some(a.saturating_add(b)),
        );
    }

    #[test]
    fn i8_eval_matches_checked_sub() {
        assert_binary_eval(IntOp::Sub, OverflowPolicy::Checked, |a: i8, b| {
            a.checked_sub(b)
        });
    }

    #[test]
    fn i8_eval_matches_wrapping_sub() {
        assert_binary_eval(IntOp::Sub, OverflowPolicy::Wrapping, |a: i8, b| {
            Some(a.wrapping_sub(b))
        });
    }

    #[test]
    fn i8_eval_matches_saturating_sub() {
        assert_binary_eval(
            IntOp::Sub,
            OverflowPolicy::Saturating,
            |a: i8, b| Some(a.saturating_sub(b)),
        );
    }

    #[test]
    fn i8_eval_matches_checked_mul() {
        assert_binary_eval(IntOp::Mul, OverflowPolicy::Checked, |a: i8, b| {
            a.checked_mul(b)
        });
    }

    #[test]
    fn i8_eval_matches_wrapping_mul() {
        assert_binary_eval(IntOp::Mul, OverflowPolicy::Wrapping, |a: i8, b| {
            Some(a.wrapping_mul(b))
        });
    }

    #[test]
    fn i8_eval_matches_saturating_mul() {
        assert_binary_eval(
            IntOp::Mul,
            OverflowPolicy::Saturating,
            |a: i8, b| Some(a.saturating_mul(b)),
        );
    }

    #[test]
    fn i8_eval_matches_checked_div() {
        assert_binary_eval(IntOp::Div, OverflowPolicy::Checked, |a: i8, b| {
            a.checked_div(b)
        });
    }

    #[test]
    fn i8_eval_matches_wrapping_div() {
        assert_binary_eval(IntOp::Div, OverflowPolicy::Wrapping, |a: i8, b| {
            (b != 0).then(|| a.wrapping_div(b))
        });
    }

    #[test]
    fn i8_eval_matches_saturating_div() {
        assert_binary_eval(
            IntOp::Div,
            OverflowPolicy::Saturating,
            |a: i8, b| (b != 0).then(|| a.saturating_div(b)),
        );
    }

    #[test]
    fn i8_eval_matches_checked_rem() {
        assert_binary_eval(IntOp::Rem, OverflowPolicy::Checked, |a: i8, b| {
            a.checked_rem(b)
        });
    }

    #[test]
    fn i8_eval_matches_wrapping_rem() {
        assert_binary_eval(IntOp::Rem, OverflowPolicy::Wrapping, |a: i8, b| {
            (b != 0).then(|| a.wrapping_rem(b))
        });
    }

    #[test]
    fn i8_eval_matches_checked_div_euclid() {
        assert_binary_eval(
            IntOp::DivEuclid,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_div_euclid(b),
        );
    }

    #[test]
    fn i8_eval_matches_wrapping_div_euclid() {
        assert_binary_eval(
            IntOp::DivEuclid,
            OverflowPolicy::Wrapping,
            |a: i8, b| (b != 0).then(|| a.wrapping_div_euclid(b)),
        );
    }

    #[test]
    fn i8_eval_matches_checked_rem_euclid() {
        assert_binary_eval(
            IntOp::RemEuclid,
            OverflowPolicy::Checked,
            |a: i8, b| a.checked_rem_euclid(b),
        );
    }

    #[test]
    fn i8_eval_matches_wrapping_rem_euclid() {
        assert_binary_eval(
            IntOp::RemEuclid,
            OverflowPolicy::Wrapping,
            |a: i8, b| (b != 0).then(|| a.wrapping_rem_euclid(b)),
        );
    }

    #[test]
    fn i8_eval_matches_checked_bit_and() {
        assert_binary_eval(
            IntOp::BitAnd,
            OverflowPolicy::Checked,
            |a: i8, b| Some(a & b),
        );
    }

    #[test]
    fn i8_eval_matches_wrapping_bit_and() {
        assert_binary_eval(
            IntOp::BitAnd,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a & b),
        );
    }

    #[test]
    fn i8_eval_matches_checked_bit_or() {
        assert_binary_eval(
            IntOp::BitOr,
            OverflowPolicy::Checked,
            |a: i8, b| Some(a | b),
        );
    }

    #[test]
    fn i8_eval_matches_wrapping_bit_or() {
        assert_binary_eval(
            IntOp::BitOr,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a | b),
        );
    }

    #[test]
    fn i8_eval_matches_checked_bit_xor() {
        assert_binary_eval(
            IntOp::BitXor,
            OverflowPolicy::Checked,
            |a: i8, b| Some(a ^ b),
        );
    }

    #[test]
    fn i8_eval_matches_wrapping_bit_xor() {
        assert_binary_eval(
            IntOp::BitXor,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a ^ b),
        );
    }

    #[test]
    fn i8_eval_matches_checked_midpoint() {
        assert_binary_eval(
            IntOp::Midpoint,
            OverflowPolicy::Checked,
            |a: i8, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn i8_eval_matches_wrapping_midpoint() {
        assert_binary_eval(
            IntOp::Midpoint,
            OverflowPolicy::Wrapping,
            |a: i8, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn i8_eval_matches_checked_shr() {
        assert_shift_eval(IntOp::Shr, OverflowPolicy::Checked, |a: i8, s| {
            a.checked_shr(s)
        });
    }

    #[test]
    fn i8_eval_matches_wrapping_shr() {
        assert_shift_eval(IntOp::Shr, OverflowPolicy::Wrapping, |a: i8, s| {
            Some(a.wrapping_shr(s))
        });
    }

    #[test]
    fn i8_eval_matches_checked_unbounded_shr() {
        assert_shift_eval(
            IntOp::UnboundedShr,
            OverflowPolicy::Checked,
            |a: i8, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn i8_eval_matches_wrapping_unbounded_shr() {
        assert_shift_eval(
            IntOp::UnboundedShr,
            OverflowPolicy::Wrapping,
            |a: i8, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn i8_eval_matches_checked_neg() {
        assert_unary_eval(IntOp::Neg, OverflowPolicy::Checked, |a: i8| {
            a.checked_neg()
        });
    }

    #[test]
    fn i8_eval_matches_wrapping_neg() {
        assert_unary_eval(IntOp::Neg, OverflowPolicy::Wrapping, |a: i8| {
            Some(a.wrapping_neg())
        });
    }

    #[test]
    fn i8_eval_matches_checked_not() {
        assert_unary_eval(IntOp::Not, OverflowPolicy::Checked, |a: i8| {
            Some(!a)
        });
    }

    #[test]
    fn i8_eval_matches_wrapping_not() {
        assert_unary_eval(IntOp::Not, OverflowPolicy::Wrapping, |a: i8| {
            Some(!a)
        });
    }

    #[test]
    fn i8_eval_matches_saturating_neg() {
        assert_unary_eval(IntOp::Neg, OverflowPolicy::Saturating, |a: i8| {
            Some(a.saturating_neg())
        });
    }

    #[test]
    fn i8_eval_matches_checked_abs() {
        assert_unary_eval(IntOp::Abs, OverflowPolicy::Checked, |a: i8| {
            a.checked_abs()
        });
    }

    #[test]
    fn i8_eval_matches_wrapping_abs() {
        assert_unary_eval(IntOp::Abs, OverflowPolicy::Wrapping, |a: i8| {
            Some(a.wrapping_abs())
        });
    }

    #[test]
    fn i8_eval_matches_saturating_abs() {
        assert_unary_eval(IntOp::Abs, OverflowPolicy::Saturating, |a: i8| {
            Some(a.saturating_abs())
        });
    }

    #[test]
    fn i8_eval_matches_checked_isqrt() {
        assert_unary_eval(IntOp::Isqrt, OverflowPolicy::Checked, |a: i8| {
            a.checked_isqrt()
        });
    }

    // -------------------------------------------------------------------------
    // u128: soundness on boundary samples

    #[test]
    fn u128_checked_add_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_add(b),
        );
    }

    #[test]
    fn u128_checked_add_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_add(b),
        );
    }

    #[test]
    fn u128_wrapping_add_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a.wrapping_add(b)),
        );
    }

    #[test]
    fn u128_wrapping_add_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a.wrapping_add(b)),
        );
    }

    #[test]
    fn u128_saturating_add_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: u128, b| Some(a.saturating_add(b)),
        );
    }

    #[test]
    fn u128_saturating_add_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: u128, b| Some(a.saturating_add(b)),
        );
    }

    #[test]
    fn u128_checked_sub_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_sub(b),
        );
    }

    #[test]
    fn u128_checked_sub_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_sub(b),
        );
    }

    #[test]
    fn u128_wrapping_sub_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a.wrapping_sub(b)),
        );
    }

    #[test]
    fn u128_wrapping_sub_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a.wrapping_sub(b)),
        );
    }

    #[test]
    fn u128_saturating_sub_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: u128, b| Some(a.saturating_sub(b)),
        );
    }

    #[test]
    fn u128_saturating_sub_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: u128, b| Some(a.saturating_sub(b)),
        );
    }

    #[test]
    fn u128_checked_mul_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_mul(b),
        );
    }

    #[test]
    fn u128_checked_mul_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_mul(b),
        );
    }

    #[test]
    fn u128_wrapping_mul_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a.wrapping_mul(b)),
        );
    }

    #[test]
    fn u128_wrapping_mul_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a.wrapping_mul(b)),
        );
    }

    #[test]
    fn u128_saturating_mul_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: u128, b| Some(a.saturating_mul(b)),
        );
    }

    #[test]
    fn u128_saturating_mul_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: u128, b| Some(a.saturating_mul(b)),
        );
    }

    #[test]
    fn u128_checked_div_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_div(b),
        );
    }

    #[test]
    fn u128_checked_div_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_div(b),
        );
    }

    #[test]
    fn u128_wrapping_div_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u128, b| (b != 0).then(|| a.wrapping_div(b)),
        );
    }

    #[test]
    fn u128_wrapping_div_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u128, b| (b != 0).then(|| a.wrapping_div(b)),
        );
    }

    #[test]
    fn u128_saturating_div_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: u128, b| (b != 0).then(|| a.saturating_div(b)),
        );
    }

    #[test]
    fn u128_saturating_div_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: u128, b| (b != 0).then(|| a.saturating_div(b)),
        );
    }

    #[test]
    fn u128_checked_rem_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_rem(b),
        );
    }

    #[test]
    fn u128_checked_rem_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_rem(b),
        );
    }

    #[test]
    fn u128_wrapping_rem_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u128, b| (b != 0).then(|| a.wrapping_rem(b)),
        );
    }

    #[test]
    fn u128_wrapping_rem_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u128, b| (b != 0).then(|| a.wrapping_rem(b)),
        );
    }

    #[test]
    fn u128_checked_div_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_div_euclid(b),
        );
    }

    #[test]
    fn u128_checked_div_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_div_euclid(b),
        );
    }

    #[test]
    fn u128_wrapping_div_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u128, b| (b != 0).then(|| a.wrapping_div_euclid(b)),
        );
    }

    #[test]
    fn u128_wrapping_div_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u128, b| (b != 0).then(|| a.wrapping_div_euclid(b)),
        );
    }

    #[test]
    fn u128_checked_rem_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_rem_euclid(b),
        );
    }

    #[test]
    fn u128_checked_rem_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_rem_euclid(b),
        );
    }

    #[test]
    fn u128_wrapping_rem_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u128, b| (b != 0).then(|| a.wrapping_rem_euclid(b)),
        );
    }

    #[test]
    fn u128_wrapping_rem_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u128, b| (b != 0).then(|| a.wrapping_rem_euclid(b)),
        );
    }

    #[test]
    fn u128_checked_bit_and_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u128, b| Some(a & b),
        );
    }

    #[test]
    fn u128_checked_bit_and_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u128, b| Some(a & b),
        );
    }

    #[test]
    fn u128_wrapping_bit_and_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a & b),
        );
    }

    #[test]
    fn u128_wrapping_bit_and_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a & b),
        );
    }

    #[test]
    fn u128_checked_bit_or_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u128, b| Some(a | b),
        );
    }

    #[test]
    fn u128_checked_bit_or_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u128, b| Some(a | b),
        );
    }

    #[test]
    fn u128_wrapping_bit_or_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a | b),
        );
    }

    #[test]
    fn u128_wrapping_bit_or_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a | b),
        );
    }

    #[test]
    fn u128_checked_bit_xor_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u128, b| Some(a ^ b),
        );
    }

    #[test]
    fn u128_checked_bit_xor_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u128, b| Some(a ^ b),
        );
    }

    #[test]
    fn u128_wrapping_bit_xor_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a ^ b),
        );
    }

    #[test]
    fn u128_wrapping_bit_xor_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a ^ b),
        );
    }

    #[test]
    fn u128_checked_midpoint_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: u128, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn u128_checked_midpoint_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: u128, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn u128_wrapping_midpoint_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn u128_wrapping_midpoint_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn u128_checked_shr_amount_is_sound() {
        assert_shift_sound(
            IntOp::Shr,
            OverflowPolicy::Checked,
            |a: u128, s| a.checked_shr(s),
        );
    }

    #[test]
    fn u128_wrapping_shr_amount_is_sound() {
        assert_shift_sound(
            IntOp::Shr,
            OverflowPolicy::Wrapping,
            |a: u128, s| Some(a.wrapping_shr(s)),
        );
    }

    #[test]
    fn u128_checked_unbounded_shr_amount_is_sound() {
        assert_shift_sound(
            IntOp::UnboundedShr,
            OverflowPolicy::Checked,
            |a: u128, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn u128_wrapping_unbounded_shr_amount_is_sound() {
        assert_shift_sound(
            IntOp::UnboundedShr,
            OverflowPolicy::Wrapping,
            |a: u128, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn u128_checked_shl_amount_is_sound() {
        assert_shift_sound(
            IntOp::Shl,
            OverflowPolicy::Checked,
            |a: u128, s| a.checked_shl(s),
        );
    }

    #[test]
    fn u128_wrapping_shl_amount_is_sound() {
        assert_shift_sound(
            IntOp::Shl,
            OverflowPolicy::Wrapping,
            |a: u128, s| Some(a.wrapping_shl(s)),
        );
    }

    #[test]
    fn u128_unbounded_shl_amount_is_sound() {
        assert_shift_sound(
            IntOp::UnboundedShl,
            OverflowPolicy::Checked,
            |a: u128, s| Some(a.unbounded_shl(s)),
        );
    }

    #[test]
    fn u128_eval_matches_unbounded_shl() {
        assert_shift_eval(
            IntOp::UnboundedShl,
            OverflowPolicy::Checked,
            |a: u128, s| Some(a.unbounded_shl(s)),
        );
    }

    #[test]
    fn u128_checked_neg_is_sound() {
        assert_unary_sound(IntOp::Neg, OverflowPolicy::Checked, |a: u128| {
            a.checked_neg()
        });
    }

    #[test]
    fn u128_wrapping_neg_is_sound() {
        assert_unary_sound(IntOp::Neg, OverflowPolicy::Wrapping, |a: u128| {
            Some(a.wrapping_neg())
        });
    }

    #[test]
    fn u128_checked_not_is_sound() {
        assert_unary_sound(IntOp::Not, OverflowPolicy::Checked, |a: u128| {
            Some(!a)
        });
    }

    #[test]
    fn u128_wrapping_not_is_sound() {
        assert_unary_sound(IntOp::Not, OverflowPolicy::Wrapping, |a: u128| {
            Some(!a)
        });
    }

    #[test]
    fn u128_checked_isqrt_is_sound() {
        assert_unary_sound(IntOp::Isqrt, OverflowPolicy::Checked, |a: u128| {
            Some(a.isqrt())
        });
    }

    // -------------------------------------------------------------------------
    // u128: eval

    #[test]
    fn u128_eval_matches_checked_add() {
        assert_binary_eval(
            IntOp::Add,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_add(b),
        );
    }

    #[test]
    fn u128_eval_matches_wrapping_add() {
        assert_binary_eval(
            IntOp::Add,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a.wrapping_add(b)),
        );
    }

    #[test]
    fn u128_eval_matches_saturating_add() {
        assert_binary_eval(
            IntOp::Add,
            OverflowPolicy::Saturating,
            |a: u128, b| Some(a.saturating_add(b)),
        );
    }

    #[test]
    fn u128_eval_matches_checked_sub() {
        assert_binary_eval(
            IntOp::Sub,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_sub(b),
        );
    }

    #[test]
    fn u128_eval_matches_wrapping_sub() {
        assert_binary_eval(
            IntOp::Sub,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a.wrapping_sub(b)),
        );
    }

    #[test]
    fn u128_eval_matches_saturating_sub() {
        assert_binary_eval(
            IntOp::Sub,
            OverflowPolicy::Saturating,
            |a: u128, b| Some(a.saturating_sub(b)),
        );
    }

    #[test]
    fn u128_eval_matches_checked_mul() {
        assert_binary_eval(
            IntOp::Mul,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_mul(b),
        );
    }

    #[test]
    fn u128_eval_matches_wrapping_mul() {
        assert_binary_eval(
            IntOp::Mul,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a.wrapping_mul(b)),
        );
    }

    #[test]
    fn u128_eval_matches_saturating_mul() {
        assert_binary_eval(
            IntOp::Mul,
            OverflowPolicy::Saturating,
            |a: u128, b| Some(a.saturating_mul(b)),
        );
    }

    #[test]
    fn u128_eval_matches_checked_div() {
        assert_binary_eval(
            IntOp::Div,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_div(b),
        );
    }

    #[test]
    fn u128_eval_matches_wrapping_div() {
        assert_binary_eval(
            IntOp::Div,
            OverflowPolicy::Wrapping,
            |a: u128, b| (b != 0).then(|| a.wrapping_div(b)),
        );
    }

    #[test]
    fn u128_eval_matches_saturating_div() {
        assert_binary_eval(
            IntOp::Div,
            OverflowPolicy::Saturating,
            |a: u128, b| (b != 0).then(|| a.saturating_div(b)),
        );
    }

    #[test]
    fn u128_eval_matches_checked_rem() {
        assert_binary_eval(
            IntOp::Rem,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_rem(b),
        );
    }

    #[test]
    fn u128_eval_matches_wrapping_rem() {
        assert_binary_eval(
            IntOp::Rem,
            OverflowPolicy::Wrapping,
            |a: u128, b| (b != 0).then(|| a.wrapping_rem(b)),
        );
    }

    #[test]
    fn u128_eval_matches_checked_div_euclid() {
        assert_binary_eval(
            IntOp::DivEuclid,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_div_euclid(b),
        );
    }

    #[test]
    fn u128_eval_matches_wrapping_div_euclid() {
        assert_binary_eval(
            IntOp::DivEuclid,
            OverflowPolicy::Wrapping,
            |a: u128, b| (b != 0).then(|| a.wrapping_div_euclid(b)),
        );
    }

    #[test]
    fn u128_eval_matches_checked_rem_euclid() {
        assert_binary_eval(
            IntOp::RemEuclid,
            OverflowPolicy::Checked,
            |a: u128, b| a.checked_rem_euclid(b),
        );
    }

    #[test]
    fn u128_eval_matches_wrapping_rem_euclid() {
        assert_binary_eval(
            IntOp::RemEuclid,
            OverflowPolicy::Wrapping,
            |a: u128, b| (b != 0).then(|| a.wrapping_rem_euclid(b)),
        );
    }

    #[test]
    fn u128_eval_matches_checked_bit_and() {
        assert_binary_eval(
            IntOp::BitAnd,
            OverflowPolicy::Checked,
            |a: u128, b| Some(a & b),
        );
    }

    #[test]
    fn u128_eval_matches_wrapping_bit_and() {
        assert_binary_eval(
            IntOp::BitAnd,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a & b),
        );
    }

    #[test]
    fn u128_eval_matches_checked_bit_or() {
        assert_binary_eval(
            IntOp::BitOr,
            OverflowPolicy::Checked,
            |a: u128, b| Some(a | b),
        );
    }

    #[test]
    fn u128_eval_matches_wrapping_bit_or() {
        assert_binary_eval(
            IntOp::BitOr,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a | b),
        );
    }

    #[test]
    fn u128_eval_matches_checked_bit_xor() {
        assert_binary_eval(
            IntOp::BitXor,
            OverflowPolicy::Checked,
            |a: u128, b| Some(a ^ b),
        );
    }

    #[test]
    fn u128_eval_matches_wrapping_bit_xor() {
        assert_binary_eval(
            IntOp::BitXor,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a ^ b),
        );
    }

    #[test]
    fn u128_eval_matches_checked_midpoint() {
        assert_binary_eval(
            IntOp::Midpoint,
            OverflowPolicy::Checked,
            |a: u128, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn u128_eval_matches_wrapping_midpoint() {
        assert_binary_eval(
            IntOp::Midpoint,
            OverflowPolicy::Wrapping,
            |a: u128, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn u128_eval_matches_checked_shr() {
        assert_shift_eval(IntOp::Shr, OverflowPolicy::Checked, |a: u128, s| {
            a.checked_shr(s)
        });
    }

    #[test]
    fn u128_eval_matches_wrapping_shr() {
        assert_shift_eval(
            IntOp::Shr,
            OverflowPolicy::Wrapping,
            |a: u128, s| Some(a.wrapping_shr(s)),
        );
    }

    #[test]
    fn u128_eval_matches_checked_unbounded_shr() {
        assert_shift_eval(
            IntOp::UnboundedShr,
            OverflowPolicy::Checked,
            |a: u128, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn u128_eval_matches_wrapping_unbounded_shr() {
        assert_shift_eval(
            IntOp::UnboundedShr,
            OverflowPolicy::Wrapping,
            |a: u128, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn u128_eval_matches_checked_neg() {
        assert_unary_eval(IntOp::Neg, OverflowPolicy::Checked, |a: u128| {
            a.checked_neg()
        });
    }

    #[test]
    fn u128_eval_matches_wrapping_neg() {
        assert_unary_eval(IntOp::Neg, OverflowPolicy::Wrapping, |a: u128| {
            Some(a.wrapping_neg())
        });
    }

    #[test]
    fn u128_eval_matches_checked_not() {
        assert_unary_eval(IntOp::Not, OverflowPolicy::Checked, |a: u128| {
            Some(!a)
        });
    }

    #[test]
    fn u128_eval_matches_wrapping_not() {
        assert_unary_eval(IntOp::Not, OverflowPolicy::Wrapping, |a: u128| {
            Some(!a)
        });
    }

    #[test]
    fn u128_eval_matches_checked_isqrt() {
        assert_unary_eval(IntOp::Isqrt, OverflowPolicy::Checked, |a: u128| {
            Some(a.isqrt())
        });
    }

    // -------------------------------------------------------------------------
    // i128: soundness on boundary samples

    #[test]
    fn i128_checked_add_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_add(b),
        );
    }

    #[test]
    fn i128_checked_add_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_add(b),
        );
    }

    #[test]
    fn i128_wrapping_add_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a.wrapping_add(b)),
        );
    }

    #[test]
    fn i128_wrapping_add_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a.wrapping_add(b)),
        );
    }

    #[test]
    fn i128_saturating_add_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: i128, b| Some(a.saturating_add(b)),
        );
    }

    #[test]
    fn i128_saturating_add_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Add,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: i128, b| Some(a.saturating_add(b)),
        );
    }

    #[test]
    fn i128_checked_sub_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_sub(b),
        );
    }

    #[test]
    fn i128_checked_sub_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_sub(b),
        );
    }

    #[test]
    fn i128_wrapping_sub_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a.wrapping_sub(b)),
        );
    }

    #[test]
    fn i128_wrapping_sub_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a.wrapping_sub(b)),
        );
    }

    #[test]
    fn i128_saturating_sub_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: i128, b| Some(a.saturating_sub(b)),
        );
    }

    #[test]
    fn i128_saturating_sub_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Sub,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: i128, b| Some(a.saturating_sub(b)),
        );
    }

    #[test]
    fn i128_checked_mul_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_mul(b),
        );
    }

    #[test]
    fn i128_checked_mul_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_mul(b),
        );
    }

    #[test]
    fn i128_wrapping_mul_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a.wrapping_mul(b)),
        );
    }

    #[test]
    fn i128_wrapping_mul_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a.wrapping_mul(b)),
        );
    }

    #[test]
    fn i128_saturating_mul_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: i128, b| Some(a.saturating_mul(b)),
        );
    }

    #[test]
    fn i128_saturating_mul_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Mul,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: i128, b| Some(a.saturating_mul(b)),
        );
    }

    #[test]
    fn i128_checked_div_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_div(b),
        );
    }

    #[test]
    fn i128_checked_div_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_div(b),
        );
    }

    #[test]
    fn i128_wrapping_div_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i128, b| (b != 0).then(|| a.wrapping_div(b)),
        );
    }

    #[test]
    fn i128_wrapping_div_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i128, b| (b != 0).then(|| a.wrapping_div(b)),
        );
    }

    #[test]
    fn i128_saturating_div_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Valid,
            OverflowPolicy::Saturating,
            |a: i128, b| (b != 0).then(|| a.saturating_div(b)),
        );
    }

    #[test]
    fn i128_saturating_div_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Div,
            Operand::Every,
            OverflowPolicy::Saturating,
            |a: i128, b| (b != 0).then(|| a.saturating_div(b)),
        );
    }

    #[test]
    fn i128_checked_rem_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_rem(b),
        );
    }

    #[test]
    fn i128_checked_rem_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_rem(b),
        );
    }

    #[test]
    fn i128_wrapping_rem_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i128, b| (b != 0).then(|| a.wrapping_rem(b)),
        );
    }

    #[test]
    fn i128_wrapping_rem_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Rem,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i128, b| (b != 0).then(|| a.wrapping_rem(b)),
        );
    }

    #[test]
    fn i128_checked_div_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_div_euclid(b),
        );
    }

    #[test]
    fn i128_checked_div_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_div_euclid(b),
        );
    }

    #[test]
    fn i128_wrapping_div_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i128, b| (b != 0).then(|| a.wrapping_div_euclid(b)),
        );
    }

    #[test]
    fn i128_wrapping_div_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::DivEuclid,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i128, b| (b != 0).then(|| a.wrapping_div_euclid(b)),
        );
    }

    #[test]
    fn i128_checked_rem_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_rem_euclid(b),
        );
    }

    #[test]
    fn i128_checked_rem_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_rem_euclid(b),
        );
    }

    #[test]
    fn i128_wrapping_rem_euclid_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i128, b| (b != 0).then(|| a.wrapping_rem_euclid(b)),
        );
    }

    #[test]
    fn i128_wrapping_rem_euclid_primitive_is_sound() {
        assert_binary_sound(
            IntOp::RemEuclid,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i128, b| (b != 0).then(|| a.wrapping_rem_euclid(b)),
        );
    }

    #[test]
    fn i128_checked_bit_and_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i128, b| Some(a & b),
        );
    }

    #[test]
    fn i128_checked_bit_and_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i128, b| Some(a & b),
        );
    }

    #[test]
    fn i128_wrapping_bit_and_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a & b),
        );
    }

    #[test]
    fn i128_wrapping_bit_and_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitAnd,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a & b),
        );
    }

    #[test]
    fn i128_checked_bit_or_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i128, b| Some(a | b),
        );
    }

    #[test]
    fn i128_checked_bit_or_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i128, b| Some(a | b),
        );
    }

    #[test]
    fn i128_wrapping_bit_or_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a | b),
        );
    }

    #[test]
    fn i128_wrapping_bit_or_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitOr,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a | b),
        );
    }

    #[test]
    fn i128_checked_bit_xor_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i128, b| Some(a ^ b),
        );
    }

    #[test]
    fn i128_checked_bit_xor_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i128, b| Some(a ^ b),
        );
    }

    #[test]
    fn i128_wrapping_bit_xor_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a ^ b),
        );
    }

    #[test]
    fn i128_wrapping_bit_xor_primitive_is_sound() {
        assert_binary_sound(
            IntOp::BitXor,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a ^ b),
        );
    }

    #[test]
    fn i128_checked_midpoint_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Valid,
            OverflowPolicy::Checked,
            |a: i128, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn i128_checked_midpoint_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Every,
            OverflowPolicy::Checked,
            |a: i128, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn i128_wrapping_midpoint_same_domain_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Valid,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn i128_wrapping_midpoint_primitive_is_sound() {
        assert_binary_sound(
            IntOp::Midpoint,
            Operand::Every,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn i128_checked_shr_amount_is_sound() {
        assert_shift_sound(
            IntOp::Shr,
            OverflowPolicy::Checked,
            |a: i128, s| a.checked_shr(s),
        );
    }

    #[test]
    fn i128_wrapping_shr_amount_is_sound() {
        assert_shift_sound(
            IntOp::Shr,
            OverflowPolicy::Wrapping,
            |a: i128, s| Some(a.wrapping_shr(s)),
        );
    }

    #[test]
    fn i128_checked_unbounded_shr_amount_is_sound() {
        assert_shift_sound(
            IntOp::UnboundedShr,
            OverflowPolicy::Checked,
            |a: i128, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn i128_wrapping_unbounded_shr_amount_is_sound() {
        assert_shift_sound(
            IntOp::UnboundedShr,
            OverflowPolicy::Wrapping,
            |a: i128, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn i128_checked_shl_amount_is_sound() {
        assert_shift_sound(
            IntOp::Shl,
            OverflowPolicy::Checked,
            |a: i128, s| a.checked_shl(s),
        );
    }

    #[test]
    fn i128_wrapping_shl_amount_is_sound() {
        assert_shift_sound(
            IntOp::Shl,
            OverflowPolicy::Wrapping,
            |a: i128, s| Some(a.wrapping_shl(s)),
        );
    }

    #[test]
    fn i128_unbounded_shl_amount_is_sound() {
        assert_shift_sound(
            IntOp::UnboundedShl,
            OverflowPolicy::Checked,
            |a: i128, s| Some(a.unbounded_shl(s)),
        );
    }

    #[test]
    fn i128_eval_matches_unbounded_shl() {
        assert_shift_eval(
            IntOp::UnboundedShl,
            OverflowPolicy::Checked,
            |a: i128, s| Some(a.unbounded_shl(s)),
        );
    }

    #[test]
    fn i128_checked_neg_is_sound() {
        assert_unary_sound(IntOp::Neg, OverflowPolicy::Checked, |a: i128| {
            a.checked_neg()
        });
    }

    #[test]
    fn i128_wrapping_neg_is_sound() {
        assert_unary_sound(IntOp::Neg, OverflowPolicy::Wrapping, |a: i128| {
            Some(a.wrapping_neg())
        });
    }

    #[test]
    fn i128_checked_not_is_sound() {
        assert_unary_sound(IntOp::Not, OverflowPolicy::Checked, |a: i128| {
            Some(!a)
        });
    }

    #[test]
    fn i128_wrapping_not_is_sound() {
        assert_unary_sound(IntOp::Not, OverflowPolicy::Wrapping, |a: i128| {
            Some(!a)
        });
    }

    #[test]
    fn i128_saturating_neg_is_sound() {
        assert_unary_sound(
            IntOp::Neg,
            OverflowPolicy::Saturating,
            |a: i128| Some(a.saturating_neg()),
        );
    }

    #[test]
    fn i128_checked_abs_is_sound() {
        assert_unary_sound(IntOp::Abs, OverflowPolicy::Checked, |a: i128| {
            a.checked_abs()
        });
    }

    #[test]
    fn i128_wrapping_abs_is_sound() {
        assert_unary_sound(IntOp::Abs, OverflowPolicy::Wrapping, |a: i128| {
            Some(a.wrapping_abs())
        });
    }

    #[test]
    fn i128_saturating_abs_is_sound() {
        assert_unary_sound(
            IntOp::Abs,
            OverflowPolicy::Saturating,
            |a: i128| Some(a.saturating_abs()),
        );
    }

    #[test]
    fn i128_checked_isqrt_is_sound() {
        assert_unary_sound(IntOp::Isqrt, OverflowPolicy::Checked, |a: i128| {
            a.checked_isqrt()
        });
    }

    // -------------------------------------------------------------------------
    // i128: eval

    #[test]
    fn i128_eval_matches_checked_add() {
        assert_binary_eval(
            IntOp::Add,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_add(b),
        );
    }

    #[test]
    fn i128_eval_matches_wrapping_add() {
        assert_binary_eval(
            IntOp::Add,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a.wrapping_add(b)),
        );
    }

    #[test]
    fn i128_eval_matches_saturating_add() {
        assert_binary_eval(
            IntOp::Add,
            OverflowPolicy::Saturating,
            |a: i128, b| Some(a.saturating_add(b)),
        );
    }

    #[test]
    fn i128_eval_matches_checked_sub() {
        assert_binary_eval(
            IntOp::Sub,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_sub(b),
        );
    }

    #[test]
    fn i128_eval_matches_wrapping_sub() {
        assert_binary_eval(
            IntOp::Sub,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a.wrapping_sub(b)),
        );
    }

    #[test]
    fn i128_eval_matches_saturating_sub() {
        assert_binary_eval(
            IntOp::Sub,
            OverflowPolicy::Saturating,
            |a: i128, b| Some(a.saturating_sub(b)),
        );
    }

    #[test]
    fn i128_eval_matches_checked_mul() {
        assert_binary_eval(
            IntOp::Mul,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_mul(b),
        );
    }

    #[test]
    fn i128_eval_matches_wrapping_mul() {
        assert_binary_eval(
            IntOp::Mul,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a.wrapping_mul(b)),
        );
    }

    #[test]
    fn i128_eval_matches_saturating_mul() {
        assert_binary_eval(
            IntOp::Mul,
            OverflowPolicy::Saturating,
            |a: i128, b| Some(a.saturating_mul(b)),
        );
    }

    #[test]
    fn i128_eval_matches_checked_div() {
        assert_binary_eval(
            IntOp::Div,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_div(b),
        );
    }

    #[test]
    fn i128_eval_matches_wrapping_div() {
        assert_binary_eval(
            IntOp::Div,
            OverflowPolicy::Wrapping,
            |a: i128, b| (b != 0).then(|| a.wrapping_div(b)),
        );
    }

    #[test]
    fn i128_eval_matches_saturating_div() {
        assert_binary_eval(
            IntOp::Div,
            OverflowPolicy::Saturating,
            |a: i128, b| (b != 0).then(|| a.saturating_div(b)),
        );
    }

    #[test]
    fn i128_eval_matches_checked_rem() {
        assert_binary_eval(
            IntOp::Rem,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_rem(b),
        );
    }

    #[test]
    fn i128_eval_matches_wrapping_rem() {
        assert_binary_eval(
            IntOp::Rem,
            OverflowPolicy::Wrapping,
            |a: i128, b| (b != 0).then(|| a.wrapping_rem(b)),
        );
    }

    #[test]
    fn i128_eval_matches_checked_div_euclid() {
        assert_binary_eval(
            IntOp::DivEuclid,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_div_euclid(b),
        );
    }

    #[test]
    fn i128_eval_matches_wrapping_div_euclid() {
        assert_binary_eval(
            IntOp::DivEuclid,
            OverflowPolicy::Wrapping,
            |a: i128, b| (b != 0).then(|| a.wrapping_div_euclid(b)),
        );
    }

    #[test]
    fn i128_eval_matches_checked_rem_euclid() {
        assert_binary_eval(
            IntOp::RemEuclid,
            OverflowPolicy::Checked,
            |a: i128, b| a.checked_rem_euclid(b),
        );
    }

    #[test]
    fn i128_eval_matches_wrapping_rem_euclid() {
        assert_binary_eval(
            IntOp::RemEuclid,
            OverflowPolicy::Wrapping,
            |a: i128, b| (b != 0).then(|| a.wrapping_rem_euclid(b)),
        );
    }

    #[test]
    fn i128_eval_matches_checked_bit_and() {
        assert_binary_eval(
            IntOp::BitAnd,
            OverflowPolicy::Checked,
            |a: i128, b| Some(a & b),
        );
    }

    #[test]
    fn i128_eval_matches_wrapping_bit_and() {
        assert_binary_eval(
            IntOp::BitAnd,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a & b),
        );
    }

    #[test]
    fn i128_eval_matches_checked_bit_or() {
        assert_binary_eval(
            IntOp::BitOr,
            OverflowPolicy::Checked,
            |a: i128, b| Some(a | b),
        );
    }

    #[test]
    fn i128_eval_matches_wrapping_bit_or() {
        assert_binary_eval(
            IntOp::BitOr,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a | b),
        );
    }

    #[test]
    fn i128_eval_matches_checked_bit_xor() {
        assert_binary_eval(
            IntOp::BitXor,
            OverflowPolicy::Checked,
            |a: i128, b| Some(a ^ b),
        );
    }

    #[test]
    fn i128_eval_matches_wrapping_bit_xor() {
        assert_binary_eval(
            IntOp::BitXor,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a ^ b),
        );
    }

    #[test]
    fn i128_eval_matches_checked_midpoint() {
        assert_binary_eval(
            IntOp::Midpoint,
            OverflowPolicy::Checked,
            |a: i128, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn i128_eval_matches_wrapping_midpoint() {
        assert_binary_eval(
            IntOp::Midpoint,
            OverflowPolicy::Wrapping,
            |a: i128, b| Some(a.midpoint(b)),
        );
    }

    #[test]
    fn i128_eval_matches_checked_shr() {
        assert_shift_eval(IntOp::Shr, OverflowPolicy::Checked, |a: i128, s| {
            a.checked_shr(s)
        });
    }

    #[test]
    fn i128_eval_matches_wrapping_shr() {
        assert_shift_eval(
            IntOp::Shr,
            OverflowPolicy::Wrapping,
            |a: i128, s| Some(a.wrapping_shr(s)),
        );
    }

    #[test]
    fn i128_eval_matches_checked_unbounded_shr() {
        assert_shift_eval(
            IntOp::UnboundedShr,
            OverflowPolicy::Checked,
            |a: i128, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn i128_eval_matches_wrapping_unbounded_shr() {
        assert_shift_eval(
            IntOp::UnboundedShr,
            OverflowPolicy::Wrapping,
            |a: i128, s| Some(a.unbounded_shr(s)),
        );
    }

    #[test]
    fn i128_eval_matches_checked_neg() {
        assert_unary_eval(IntOp::Neg, OverflowPolicy::Checked, |a: i128| {
            a.checked_neg()
        });
    }

    #[test]
    fn i128_eval_matches_wrapping_neg() {
        assert_unary_eval(IntOp::Neg, OverflowPolicy::Wrapping, |a: i128| {
            Some(a.wrapping_neg())
        });
    }

    #[test]
    fn i128_eval_matches_checked_not() {
        assert_unary_eval(IntOp::Not, OverflowPolicy::Checked, |a: i128| {
            Some(!a)
        });
    }

    #[test]
    fn i128_eval_matches_wrapping_not() {
        assert_unary_eval(IntOp::Not, OverflowPolicy::Wrapping, |a: i128| {
            Some(!a)
        });
    }

    #[test]
    fn i128_eval_matches_saturating_neg() {
        assert_unary_eval(IntOp::Neg, OverflowPolicy::Saturating, |a: i128| {
            Some(a.saturating_neg())
        });
    }

    #[test]
    fn i128_eval_matches_checked_abs() {
        assert_unary_eval(IntOp::Abs, OverflowPolicy::Checked, |a: i128| {
            a.checked_abs()
        });
    }

    #[test]
    fn i128_eval_matches_wrapping_abs() {
        assert_unary_eval(IntOp::Abs, OverflowPolicy::Wrapping, |a: i128| {
            Some(a.wrapping_abs())
        });
    }

    #[test]
    fn i128_eval_matches_saturating_abs() {
        assert_unary_eval(IntOp::Abs, OverflowPolicy::Saturating, |a: i128| {
            Some(a.saturating_abs())
        });
    }

    #[test]
    fn i128_eval_matches_checked_isqrt() {
        assert_unary_eval(IntOp::Isqrt, OverflowPolicy::Checked, |a: i128| {
            a.checked_isqrt()
        });
    }
}
