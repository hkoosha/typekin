pub struct Operation {
    pub name: &'static str,
    pub raw: &'static str,
    pub wrapped: &'static str,
}

impl Operation {
    #[must_use]
    const fn new(
        name: &'static str,
        raw: &'static str,
        wrapped: &'static str,
    ) -> Self {
        return Self { name, raw, wrapped };
    }
}

pub const U32_OPERATIONS: &[Operation] = &[
    Operation::new("add", "raw_add_u32", "wrapped_add_u32"),
    Operation::new("sub", "raw_sub_u32", "wrapped_sub_u32"),
    Operation::new("mul", "raw_mul_u32", "wrapped_mul_u32"),
    Operation::new("div", "raw_div_u32", "wrapped_div_u32"),
    Operation::new("rem", "raw_rem_u32", "wrapped_rem_u32"),
    Operation::new("bitand", "raw_bitand_u32", "wrapped_bitand_u32"),
    Operation::new("bitor", "raw_bitor_u32", "wrapped_bitor_u32"),
    Operation::new("bitxor", "raw_bitxor_u32", "wrapped_bitxor_u32"),
    Operation::new("not", "raw_not_u32", "wrapped_not_u32"),
    Operation::new("shl", "raw_shl_u32", "wrapped_shl_u32"),
    Operation::new("shr", "raw_shr_u32", "wrapped_shr_u32"),
    Operation::new("lt", "raw_lt_u32", "wrapped_lt_u32"),
    Operation::new("ge", "raw_ge_u32", "wrapped_ge_u32"),
    Operation::new("cmp", "raw_cmp_u32", "wrapped_cmp_u32"),
];

pub const U32_MAP_OPERATIONS: &[Operation] = &[
    Operation::new("map_add", "raw_map_add_u32", "wrapped_map_add_u32"),
    Operation::new(
        "try_map_add",
        "raw_try_map_add_u32",
        "wrapped_try_map_add_u32",
    ),
];

pub const U64_CONST_OPERATIONS: &[Operation] = &[
    Operation::new("add", "raw_add_u64", "wrapped_add_u64"),
    Operation::new("sub", "raw_sub_u64", "wrapped_sub_u64"),
    Operation::new("mul", "raw_mul_u64", "wrapped_mul_u64"),
    Operation::new("div", "raw_div_u64", "wrapped_div_u64"),
    Operation::new("rem", "raw_rem_u64", "wrapped_rem_u64"),
    Operation::new("bitand", "raw_bitand_u64", "wrapped_bitand_u64"),
    Operation::new("bitor", "raw_bitor_u64", "wrapped_bitor_u64"),
    Operation::new("bitxor", "raw_bitxor_u64", "wrapped_bitxor_u64"),
    Operation::new("not", "raw_not_u64", "wrapped_not_u64"),
    Operation::new("shl", "raw_shl_u64", "wrapped_shl_u64"),
    Operation::new("shr", "raw_shr_u64", "wrapped_shr_u64"),
];

pub const SEQUENCE_OPERATIONS: &[Operation] = &[
    Operation::new(
        "circular subtraction with output conversion",
        "raw_sub_sequence",
        "wrapped_sub_sequence",
    ),
    Operation::new(
        "circular precedes",
        "raw_precedes_sequence",
        "wrapped_precedes_sequence",
    ),
];

pub const GENERIC_SEQUENCE_OPERATIONS: &[Operation] = &[
    Operation::new(
        "generic point subtraction with generic output",
        "raw_sub_generic_points",
        "wrapped_sub_generic_points",
    ),
    Operation::new(
        "generic point plus offset by hand",
        "raw_add_generic_offset",
        "wrapped_add_generic_offset",
    ),
    Operation::new(
        "generic point minus offset by hand",
        "raw_sub_generic_offset",
        "wrapped_sub_generic_offset",
    ),
    Operation::new(
        "generic circular precedes",
        "raw_precedes_sequence",
        "wrapped_precedes_generic_point",
    ),
];

/// Typekin's `NonZero` storage against the hand-written condition on the
/// primitive: the zero test joins validation's rejection, so it folds even
/// for `code64`, whose domain excludes zero through `% 3`, which LLVM does
/// not see.
pub const DOMAIN_INT_OPERATIONS: &[Operation] = &[
    Operation::new("domain code", "raw_code", "wrapped_code"),
    Operation::new("domain code64", "raw_code64", "wrapped_code64"),
    Operation::new(
        "domain even_or_band",
        "raw_even_or_band",
        "wrapped_even_or_band",
    ),
    Operation::new("domain bounded", "raw_bounded", "wrapped_bounded"),
    Operation::new("domain bits", "raw_bits", "wrapped_bits"),
    Operation::new("domain unsorted", "raw_unsorted", "wrapped_unsorted"),
    Operation::new(
        "domain overlapping",
        "raw_overlapping",
        "wrapped_overlapping",
    ),
];

/// `raw` is the condition as written: typekin must not be longer. Besides these,
/// opt-levels 1 and z also compare [`DOMAIN_INT_UNSORTED`].
pub const DOMAIN_INT_WRITTEN: &[Operation] = &[
    Operation::new("domain code as written", "written_code", "wrapped_code"),
    Operation::new(
        "domain code64 as written",
        "written_code64",
        "wrapped_code64",
    ),
    Operation::new(
        "domain even_or_band as written",
        "written_even_or_band",
        "wrapped_even_or_band",
    ),
    Operation::new(
        "domain bounded as written",
        "written_bounded",
        "wrapped_bounded",
    ),
    Operation::new("domain bits as written", "written_bits", "wrapped_bits"),
    Operation::new(
        "domain overlapping as written",
        "written_overlapping",
        "wrapped_overlapping",
    ),
];

/// `8..10 | 2..=4` as written, which typekin sorts into `2..=4 | 8..10`.
///
/// Opt-level 3 is an exception: typekin has 8 instructions there and the written
/// condition 7. Both tests are two intervals joined by `||`, but LLVM 23 treats
/// the two orders differently. It turns the written one into a `switch` over
/// the five values and that into one bit test (`0x31c >> it`). In the sorted
/// one it first joins both comparisons with an `or`, and then no branch is left
/// to make a `switch` of. The same sorted condition written by hand has the
/// same 8 instructions (`DOMAIN_INT_OPERATIONS`), so typekin adds nothing.
///
/// Joining the intervals with `|` also gives the bit test, but it is no better:
/// a single check takes as long (0.71 ns), and a loop over a slice takes two to
/// three times as long.
pub const DOMAIN_INT_UNSORTED: &[Operation] = &[
    Operation::new(
        "domain unsorted as written",
        "written_unsorted",
        "wrapped_unsorted",
    ),
];

/// Opt-levels 2 and 3: every operation equals the raw code.
pub const F64_OPERATIONS: &[Operation] = &[
    Operation::new("add", "raw_add_f64", "wrapped_add_f64"),
    Operation::new("sub", "raw_sub_f64", "wrapped_sub_f64"),
    Operation::new("mul", "raw_mul_f64", "wrapped_mul_f64"),
    Operation::new("div", "raw_div_f64", "wrapped_div_f64"),
    Operation::new("rem", "raw_rem_f64", "wrapped_rem_f64"),
    Operation::new(
        "add_assign",
        "raw_add_assign_f64",
        "wrapped_add_assign_f64",
    ),
    Operation::new(
        "mul_assign",
        "raw_mul_assign_f64",
        "wrapped_mul_assign_f64",
    ),
    Operation::new("neg", "raw_neg_f64", "wrapped_neg_f64"),
    Operation::new("add_prim", "raw_add_prim_f64", "wrapped_add_prim_f64"),
    Operation::new("eq", "raw_eq_f64", "wrapped_eq_f64"),
    Operation::new("ne", "raw_ne_f64", "wrapped_ne_f64"),
    Operation::new("lt", "raw_lt_f64", "wrapped_lt_f64"),
    Operation::new("le", "raw_le_f64", "wrapped_le_f64"),
    Operation::new("gt", "raw_gt_f64", "wrapped_gt_f64"),
    Operation::new("ge", "raw_ge_f64", "wrapped_ge_f64"),
    Operation::new(
        "partial_cmp",
        "raw_partial_cmp_f64",
        "wrapped_partial_cmp_f64",
    ),
    Operation::new("map", "raw_map_f64", "wrapped_map_f64"),
    Operation::new(
        "try_into_f32",
        "raw_try_into_f32_f64",
        "wrapped_try_into_f32_f64",
    ),
    Operation::new(
        "try_into_u8",
        "raw_try_into_u8_f64",
        "wrapped_try_into_u8_f64",
    ),
    Operation::new(
        "try_into_i32",
        "raw_try_into_i32_f64",
        "wrapped_try_into_i32_f64",
    ),
    Operation::new(
        "try_into_u32",
        "raw_try_into_u32_f64",
        "wrapped_try_into_u32_f64",
    ),
    Operation::new(
        "try_into_i64",
        "raw_try_into_i64_f64",
        "wrapped_try_into_i64_f64",
    ),
    Operation::new(
        "try_into_u64",
        "raw_try_into_u64_f64",
        "wrapped_try_into_u64_f64",
    ),
    Operation::new("abs", "raw_abs_f64", "wrapped_abs_f64"),
    Operation::new("signum", "raw_signum_f64", "wrapped_signum_f64"),
    Operation::new("copysign", "raw_copysign_f64", "wrapped_copysign_f64"),
    Operation::new("recip", "raw_recip_f64", "wrapped_recip_f64"),
    Operation::new("min", "raw_min_f64", "wrapped_min_f64"),
    Operation::new("max", "raw_max_f64", "wrapped_max_f64"),
    Operation::new("to_bits", "raw_to_bits_f64", "wrapped_to_bits_f64"),
    Operation::new("from_bits", "raw_from_bits_f64", "wrapped_from_bits_f64"),
    Operation::new("classify", "raw_classify_f64", "wrapped_classify_f64"),
    Operation::new("sum", "raw_sum_f64", "wrapped_sum_f64"),
    Operation::new("product", "raw_product_f64", "wrapped_product_f64"),
    Operation::new("dot", "raw_dot_f64", "wrapped_dot_f64"),
    Operation::new("floor", "raw_floor_f64", "wrapped_floor_f64"),
    Operation::new("sqrt", "raw_sqrt_f64", "wrapped_sqrt_f64"),
    Operation::new("mul_add", "raw_mul_add_f64", "wrapped_mul_add_f64"),
];

/// Opt-levels 1, s, and z: checked conversions equal the same check behind
/// one `#[inline(always)]` layer (`written_*`), which is all typekin adds.
pub const F64_SIZE_OPERATIONS: &[Operation] = &[
    Operation::new("add", "raw_add_f64", "wrapped_add_f64"),
    Operation::new("sub", "raw_sub_f64", "wrapped_sub_f64"),
    Operation::new("mul", "raw_mul_f64", "wrapped_mul_f64"),
    Operation::new("div", "raw_div_f64", "wrapped_div_f64"),
    Operation::new("rem", "raw_rem_f64", "wrapped_rem_f64"),
    Operation::new(
        "add_assign",
        "raw_add_assign_f64",
        "wrapped_add_assign_f64",
    ),
    Operation::new(
        "mul_assign",
        "raw_mul_assign_f64",
        "wrapped_mul_assign_f64",
    ),
    Operation::new("neg", "raw_neg_f64", "wrapped_neg_f64"),
    Operation::new("add_prim", "raw_add_prim_f64", "wrapped_add_prim_f64"),
    Operation::new("eq", "raw_eq_f64", "wrapped_eq_f64"),
    Operation::new("ne", "raw_ne_f64", "wrapped_ne_f64"),
    Operation::new("lt", "raw_lt_f64", "wrapped_lt_f64"),
    Operation::new("le", "raw_le_f64", "wrapped_le_f64"),
    Operation::new("gt", "raw_gt_f64", "wrapped_gt_f64"),
    Operation::new("ge", "raw_ge_f64", "wrapped_ge_f64"),
    Operation::new(
        "partial_cmp",
        "raw_partial_cmp_f64",
        "wrapped_partial_cmp_f64",
    ),
    Operation::new("map", "raw_map_f64", "wrapped_map_f64"),
    Operation::new(
        "try_into_f32",
        "written_try_into_f32_f64",
        "wrapped_try_into_f32_f64",
    ),
    Operation::new(
        "try_into_u8",
        "written_try_into_u8_f64",
        "wrapped_try_into_u8_f64",
    ),
    Operation::new(
        "try_into_i32",
        "written_try_into_i32_f64",
        "wrapped_try_into_i32_f64",
    ),
    Operation::new(
        "try_into_u32",
        "written_try_into_u32_f64",
        "wrapped_try_into_u32_f64",
    ),
    Operation::new(
        "try_into_i64",
        "written_try_into_i64_f64",
        "wrapped_try_into_i64_f64",
    ),
    Operation::new(
        "try_into_u64",
        "written_try_into_u64_f64",
        "wrapped_try_into_u64_f64",
    ),
    Operation::new("abs", "raw_abs_f64", "wrapped_abs_f64"),
    Operation::new("signum", "raw_signum_f64", "wrapped_signum_f64"),
    Operation::new("copysign", "raw_copysign_f64", "wrapped_copysign_f64"),
    Operation::new("recip", "raw_recip_f64", "wrapped_recip_f64"),
    Operation::new("min", "raw_min_f64", "wrapped_min_f64"),
    Operation::new("max", "raw_max_f64", "wrapped_max_f64"),
    Operation::new("to_bits", "raw_to_bits_f64", "wrapped_to_bits_f64"),
    Operation::new("from_bits", "raw_from_bits_f64", "wrapped_from_bits_f64"),
    Operation::new("classify", "raw_classify_f64", "wrapped_classify_f64"),
    Operation::new("sum", "raw_sum_f64", "wrapped_sum_f64"),
    Operation::new("product", "raw_product_f64", "wrapped_product_f64"),
    Operation::new("dot", "raw_dot_f64", "wrapped_dot_f64"),
    Operation::new("floor", "raw_floor_f64", "wrapped_floor_f64"),
    Operation::new("sqrt", "raw_sqrt_f64", "wrapped_sqrt_f64"),
    Operation::new("mul_add", "raw_mul_add_f64", "wrapped_mul_add_f64"),
];

pub const F32_OPERATIONS: &[Operation] = &[
    Operation::new("add", "raw_add_f32", "wrapped_add_f32"),
    Operation::new("sub", "raw_sub_f32", "wrapped_sub_f32"),
    Operation::new("mul", "raw_mul_f32", "wrapped_mul_f32"),
    Operation::new("div", "raw_div_f32", "wrapped_div_f32"),
    Operation::new("rem", "raw_rem_f32", "wrapped_rem_f32"),
    Operation::new(
        "add_assign",
        "raw_add_assign_f32",
        "wrapped_add_assign_f32",
    ),
    Operation::new(
        "mul_assign",
        "raw_mul_assign_f32",
        "wrapped_mul_assign_f32",
    ),
    Operation::new("neg", "raw_neg_f32", "wrapped_neg_f32"),
    Operation::new("add_prim", "raw_add_prim_f32", "wrapped_add_prim_f32"),
    Operation::new("eq", "raw_eq_f32", "wrapped_eq_f32"),
    Operation::new("ne", "raw_ne_f32", "wrapped_ne_f32"),
    Operation::new("lt", "raw_lt_f32", "wrapped_lt_f32"),
    Operation::new("le", "raw_le_f32", "wrapped_le_f32"),
    Operation::new("gt", "raw_gt_f32", "wrapped_gt_f32"),
    Operation::new("ge", "raw_ge_f32", "wrapped_ge_f32"),
    Operation::new(
        "partial_cmp",
        "raw_partial_cmp_f32",
        "wrapped_partial_cmp_f32",
    ),
    Operation::new("map", "raw_map_f32", "wrapped_map_f32"),
    Operation::new("into_f64", "raw_into_f64_f32", "wrapped_into_f64_f32"),
    Operation::new(
        "try_into_u8",
        "raw_try_into_u8_f32",
        "wrapped_try_into_u8_f32",
    ),
    Operation::new(
        "try_into_i32",
        "raw_try_into_i32_f32",
        "wrapped_try_into_i32_f32",
    ),
    Operation::new(
        "try_into_u32",
        "raw_try_into_u32_f32",
        "wrapped_try_into_u32_f32",
    ),
    Operation::new(
        "try_into_i64",
        "raw_try_into_i64_f32",
        "wrapped_try_into_i64_f32",
    ),
    Operation::new(
        "try_into_u64",
        "raw_try_into_u64_f32",
        "wrapped_try_into_u64_f32",
    ),
];

/// See `F64_SIZE_OPERATIONS`.
pub const F32_SIZE_OPERATIONS: &[Operation] = &[
    Operation::new("add", "raw_add_f32", "wrapped_add_f32"),
    Operation::new("sub", "raw_sub_f32", "wrapped_sub_f32"),
    Operation::new("mul", "raw_mul_f32", "wrapped_mul_f32"),
    Operation::new("div", "raw_div_f32", "wrapped_div_f32"),
    Operation::new("rem", "raw_rem_f32", "wrapped_rem_f32"),
    Operation::new(
        "add_assign",
        "raw_add_assign_f32",
        "wrapped_add_assign_f32",
    ),
    Operation::new(
        "mul_assign",
        "raw_mul_assign_f32",
        "wrapped_mul_assign_f32",
    ),
    Operation::new("neg", "raw_neg_f32", "wrapped_neg_f32"),
    Operation::new("add_prim", "raw_add_prim_f32", "wrapped_add_prim_f32"),
    Operation::new("eq", "raw_eq_f32", "wrapped_eq_f32"),
    Operation::new("ne", "raw_ne_f32", "wrapped_ne_f32"),
    Operation::new("lt", "raw_lt_f32", "wrapped_lt_f32"),
    Operation::new("le", "raw_le_f32", "wrapped_le_f32"),
    Operation::new("gt", "raw_gt_f32", "wrapped_gt_f32"),
    Operation::new("ge", "raw_ge_f32", "wrapped_ge_f32"),
    Operation::new(
        "partial_cmp",
        "raw_partial_cmp_f32",
        "wrapped_partial_cmp_f32",
    ),
    Operation::new("map", "raw_map_f32", "wrapped_map_f32"),
    Operation::new("into_f64", "raw_into_f64_f32", "wrapped_into_f64_f32"),
    Operation::new(
        "try_into_u8",
        "written_try_into_u8_f32",
        "wrapped_try_into_u8_f32",
    ),
    Operation::new(
        "try_into_i32",
        "written_try_into_i32_f32",
        "wrapped_try_into_i32_f32",
    ),
    Operation::new(
        "try_into_u32",
        "written_try_into_u32_f32",
        "wrapped_try_into_u32_f32",
    ),
    Operation::new(
        "try_into_i64",
        "written_try_into_i64_f32",
        "wrapped_try_into_i64_f32",
    ),
    Operation::new(
        "try_into_u64",
        "written_try_into_u64_f32",
        "wrapped_try_into_u64_f32",
    ),
];

/// NaN-free totality, validated construction, and queries the domain
/// decides against the best hand-written raw code.
pub const UNIT_OPERATIONS: &[Operation] = &[
    Operation::new("try_make", "raw_try_make_unit", "wrapped_try_make_unit"),
    Operation::new("eq", "raw_eq_unit", "wrapped_eq_unit"),
    Operation::new("lt", "raw_lt_unit", "wrapped_lt_unit"),
    Operation::new("cmp", "raw_cmp_unit", "wrapped_cmp_unit"),
    Operation::new("max", "raw_max_unit", "wrapped_max_unit"),
    Operation::new("min", "raw_min_unit", "wrapped_min_unit"),
    Operation::new(
        "hash",
        "raw_hash_at_least_one",
        "wrapped_hash_at_least_one",
    ),
    Operation::new("neg closed", "raw_neg_signed", "wrapped_neg_signed"),
    Operation::new("abs closed", "raw_abs_unit", "wrapped_abs_unit"),
    Operation::new("is_nan decided", "raw_is_nan_unit", "wrapped_is_nan_unit"),
    Operation::new(
        "is_finite decided",
        "raw_is_finite_unit",
        "wrapped_is_finite_unit",
    ),
];

/// `Ord::clamp` asserts `min <= max`; the panic location is fixture data
/// that differs between the two sides, so these compare instruction counts.
pub const UNIT_ASSERTING_OPERATIONS: &[Operation] =
    &[Operation::new("clamp", "raw_clamp_unit", "wrapped_clamp_unit")];

/// Signed `Neg` and unchecked `Neg`/`abs` on closed domains.
pub const I32_OPERATIONS: &[Operation] = &[
    Operation::new("neg_i32", "raw_neg_i32", "wrapped_neg_i32"),
    Operation::new(
        "neg_symmetric",
        "raw_neg_symmetric",
        "wrapped_neg_symmetric",
    ),
    Operation::new(
        "abs_symmetric",
        "raw_abs_symmetric",
        "wrapped_abs_symmetric",
    ),
    Operation::new(
        "abs_non_negative",
        "raw_abs_non_negative",
        "wrapped_abs_non_negative",
    ),
    Operation::new("into_f64_i32", "raw_into_f64_i32", "wrapped_into_f64_i32"),
];

/// Opt-levels 1, s, and z, with checked integer-to-float conversions against
/// the same check behind one `#[inline(always)]` layer.
pub const I32_SIZE_OPERATIONS: &[Operation] = &[
    Operation::new("neg_i32", "raw_neg_i32", "wrapped_neg_i32"),
    Operation::new(
        "neg_symmetric",
        "raw_neg_symmetric",
        "wrapped_neg_symmetric",
    ),
    Operation::new(
        "abs_symmetric",
        "raw_abs_symmetric",
        "wrapped_abs_symmetric",
    ),
    Operation::new(
        "abs_non_negative",
        "raw_abs_non_negative",
        "wrapped_abs_non_negative",
    ),
    Operation::new("into_f64_i32", "raw_into_f64_i32", "wrapped_into_f64_i32"),
    Operation::new(
        "try_into_f32_i32",
        "written_try_into_f32_i32",
        "wrapped_try_into_f32_i32",
    ),
    Operation::new(
        "try_into_f64_u64",
        "written_try_into_f64_u64",
        "wrapped_try_into_f64_u64",
    ),
];

/// Checked integer-to-float conversions against the hand-written check at
/// opt-levels 2 and 3: LLVM orders the operands of the round-trip `==`
/// differently once the value comes from a newtype, so these compare
/// instruction counts.
pub const I32_CONVERSION_OPERATIONS: &[Operation] = &[
    Operation::new(
        "try_into_f32_i32",
        "raw_try_into_f32_i32",
        "wrapped_try_into_f32_i32",
    ),
    Operation::new(
        "try_into_f64_u64",
        "raw_try_into_f64_u64",
        "wrapped_try_into_f64_u64",
    ),
];

/// Operations proven closed over their domain, and a literal macro: the
/// typekin type must compile to the bare primitive.
pub const CLOSURE_OPERATIONS: &[Operation] = &[
    Operation::new("percent div", "raw_percent_div", "wrapped_percent_div"),
    Operation::new("percent rem", "raw_percent_rem", "wrapped_percent_rem"),
    Operation::new(
        "percent bitand",
        "raw_percent_bitand",
        "wrapped_percent_bitand",
    ),
    Operation::new("percent shr", "raw_percent_shr", "wrapped_percent_shr"),
    Operation::new(
        "percent midpoint",
        "raw_percent_midpoint",
        "wrapped_percent_midpoint",
    ),
    Operation::new("literal port", "raw_lit_port", "wrapped_lit_port"),
];

/// Not provably closed: the validation stays.
pub const CLOSURE_CONTROL_OPERATIONS: &[Operation] =
    &[Operation::new("percent add", "raw_percent_add", "wrapped_percent_add")];

/// Proven `Within` friends: `of` must compile to the bare cast.
pub const WITHIN_OPERATIONS: &[Operation] = &[
    Operation::new("within score", "raw_within_score", "wrapped_within_score"),
    Operation::new(
        "within positive",
        "raw_within_positive",
        "wrapped_within_positive",
    ),
    Operation::new(
        "within signed",
        "raw_within_signed",
        "wrapped_within_signed",
    ),
    Operation::new(
        "within under checked",
        "raw_within_reported",
        "wrapped_within_reported",
    ),
    Operation::new(
        "make implied by the friend's domain",
        "raw_make_implied",
        "wrapped_make_implied",
    ),
];

/// Same-kind float `Within` is an identity; both exact widenings are
/// bare casts, even at level 0. The integer operations of the same case are
/// the negative control there.
pub const WITHIN_FLOAT_OPERATIONS: &[Operation] = &[
    Operation::new(
        "within f32 to f32",
        "raw_within_same",
        "wrapped_within_same",
    ),
    Operation::new(
        "within f32 to f64",
        "raw_within_wider",
        "wrapped_within_wider",
    ),
    Operation::new(
        "within exact i32 to f32",
        "raw_within_exact",
        "wrapped_within_exact",
    ),
];

/// A validated friend of the same pair: the check stays in safe code
/// (`WITHIN_SAFE`) and folds with `unsafe` (`WITHIN`).
pub const WITHIN_CONTROL_OPERATIONS: &[Operation] = &[
    Operation::new(
        "validated score",
        "raw_within_score",
        "wrapped_within_validated",
    ),
];

/// `make` from the values struct must compile to the hand-written shifts and
/// masks from opt-level 2. Below it, the struct argument schedules the same
/// instructions differently from plain arguments, as it does in hand-written
/// code taking a struct, so those levels compare instruction counts.
pub const PACKED_MAKE_OPERATIONS: &[Operation] =
    &[Operation::new("packed make", "raw_packed_make", "wrapped_packed_make")];

/// Packed record accessors: `with_*` and proven getters must compile to the
/// hand-written shifts and masks.
pub const PACKED_OPERATIONS: &[Operation] = &[
    Operation::new(
        "packed with_state",
        "raw_packed_with_state",
        "wrapped_packed_with_state",
    ),
    Operation::new(
        "packed version",
        "raw_packed_version",
        "wrapped_packed_version",
    ),
    Operation::new("packed data", "raw_packed_data", "wrapped_packed_data"),
    Operation::new(
        "packed sealed",
        "raw_packed_sealed",
        "wrapped_packed_sealed",
    ),
];

/// A getter that re-checks its field's domain: the check stays.
pub const PACKED_CONTROL_OPERATIONS: &[Operation] =
    &[Operation::new("packed id", "raw_packed_id", "wrapped_packed_id")];

/// `error = Name`: `try_make`, `FromStr`, and an operator under `checked`
/// must compile to hand-written code returning the same layouts.
pub const ERROR_OPERATIONS: &[Operation] = &[
    Operation::new(
        "error try_make",
        "raw_error_try_make",
        "wrapped_error_try_make",
    ),
    Operation::new(
        "error from_str",
        "raw_error_from_str",
        "wrapped_error_from_str",
    ),
    Operation::new("error add", "raw_error_add", "wrapped_error_add"),
];

pub const STEP_OPERATIONS: &[Operation] = &[
    Operation::new("step forward", "raw_step_forward", "wrapped_step_forward"),
    Operation::new(
        "step backward",
        "raw_step_backward",
        "wrapped_step_backward",
    ),
];

/// `saturating` (ADR 0016) in safe code on primitive storage
/// (`SATURATING_SAFE`): `+` and `*` equal the hand-written `saturating_*` and
/// clamp at every opt-level.
pub const SATURATING_OPERATIONS: &[Operation] = &[
    Operation::new(
        "saturating safe add",
        "raw_saturating_volume_add",
        "wrapped_saturating_volume_add",
    ),
    Operation::new(
        "saturating safe mul",
        "raw_saturating_volume_mul",
        "wrapped_saturating_volume_mul",
    ),
    Operation::new(
        "saturating safe signed add",
        "raw_saturating_balance_add",
        "wrapped_saturating_balance_add",
    ),
    Operation::new(
        "saturating safe signed mul",
        "raw_saturating_balance_mul",
        "wrapped_saturating_balance_mul",
    ),
];

/// `saturating` on the automatic enum storage of `unsafe` builds
/// (`SATURATING`), against hand-written code that assumes the domain: equal
/// from opt-level 2. Below it (and at `s`, `z`) LLVM keeps the enum
/// storage's write test of the clamped result.
pub const SATURATING_STORAGE_OPERATIONS: &[Operation] = &[
    Operation::new(
        "saturating add",
        "raw_saturating_volume_add_assumed",
        "wrapped_saturating_volume_add",
    ),
    Operation::new(
        "saturating mul",
        "raw_saturating_volume_mul_assumed",
        "wrapped_saturating_volume_mul",
    ),
    Operation::new(
        "saturating signed add",
        "raw_saturating_balance_add_assumed",
        "wrapped_saturating_balance_add",
    ),
    Operation::new(
        "saturating signed mul",
        "raw_saturating_balance_mul_assumed",
        "wrapped_saturating_balance_mul",
    ),
];

/// Enum storage and the `unsafe` forms (`STORAGE`): typekin's code equals
/// hand-written code that states the domain to LLVM.
pub const STORAGE_OPERATIONS: &[Operation] = &[
    Operation::new(
        "enum storage index",
        "raw_storage_index",
        "wrapped_storage_index",
    ),
    Operation::new(
        "enum storage divisor",
        "raw_storage_divisor",
        "wrapped_storage_divisor",
    ),
    Operation::new(
        "enum storage validation",
        "raw_storage_halve",
        "wrapped_storage_halve",
    ),
    Operation::new(
        "enum storage from a narrower type",
        "raw_storage_widened",
        "wrapped_storage_widened",
    ),
    Operation::new(
        "assumed hull index",
        "raw_assumed_index",
        "wrapped_assumed_index",
    ),
    Operation::new("int proven sum", "raw_swing_grows", "wrapped_swing_grows"),
    Operation::new(
        "niche storage complement comparison",
        "raw_niche_not_lt",
        "wrapped_niche_not_lt",
    ),
    Operation::new(
        "niche storage sign flip comparison",
        "raw_niche_flip_lt",
        "wrapped_niche_flip_lt",
    ),
    Operation::new(
        "niche storage shift comparison",
        "raw_niche_shift_lt",
        "wrapped_niche_shift_lt",
    ),
    Operation::new(
        "niche storage complement chain",
        "raw_niche_not_accum",
        "wrapped_niche_not_accum",
    ),
    Operation::new(
        "niche storage sign flip chain",
        "raw_niche_flip_accum",
        "wrapped_niche_flip_accum",
    ),
    Operation::new(
        "niche storage shift chain",
        "raw_niche_shift_accum",
        "wrapped_niche_shift_accum",
    ),
];

/// `int`'s proven sum against the same hand-written code without
/// `unchecked_add`: at opt-level 1, LLVM uses the no-wrap fact U3 states
/// (`(lhs + rhs) > lhs` becomes `rhs > 0`); from opt-level 2 it infers the
/// fact from the operands' hull itself.
pub const STORAGE_NO_WRAP_OPERATIONS: &[Operation] = &[
    Operation::new(
        "int sum without the no-wrap fact",
        "raw_swing_grows_wrapping",
        "wrapped_swing_grows",
    ),
];

/// Narrow storage's enum (a hull of at most 256 values) against
/// hand-written code on the narrow primitive that states the hull with
/// `assert_unchecked` (U1), as narrow storage of the primitive does:
/// identical from opt-level 2, and never longer at opt-level 1, where LLVM
/// keeps the checks an assumption should remove but not those the enum's
/// range removes.
pub const STORAGE_NARROW_OPERATIONS: &[Operation] = &[
    Operation::new(
        "narrow enum storage index",
        "raw_narrow_index",
        "wrapped_narrow_index",
    ),
    Operation::new(
        "narrow enum storage divisor",
        "raw_narrow_divisor",
        "wrapped_narrow_divisor",
    ),
    Operation::new(
        "narrow enum storage write",
        "raw_narrow_store",
        "wrapped_narrow_store",
    ),
];

/// Pattern storage (U6) against hand-written code that states the hull with
/// `assert_unchecked` (U1): identical from opt-level 2, and never longer at
/// opt-level 1, where LLVM keeps the checks an assumption should remove but
/// not those the storage type's range removes.
pub const PATTERN_STORAGE_OPERATIONS: &[Operation] = &[
    Operation::new(
        "pattern storage index",
        "raw_gauge_index",
        "wrapped_gauge_index",
    ),
    Operation::new(
        "pattern storage divisor",
        "raw_gauge_divisor",
        "wrapped_gauge_divisor",
    ),
    Operation::new(
        "pattern storage validation",
        "raw_gauge_halve",
        "wrapped_gauge_halve",
    ),
];

/// The same code without `unsafe` (`STORAGE_SAFE`): the checks stay.
pub const STORAGE_CONTROL_OPERATIONS: &[Operation] = &[
    Operation::new("safe index", "raw_storage_index", "wrapped_storage_index"),
    Operation::new(
        "safe divisor",
        "raw_storage_divisor",
        "wrapped_storage_divisor",
    ),
    Operation::new(
        "safe validation",
        "raw_storage_halve",
        "wrapped_storage_halve",
    ),
    Operation::new(
        "safe hull index",
        "raw_assumed_index",
        "wrapped_assumed_index",
    ),
];

/// Probes of `STORAGE` that are never longer than in `STORAGE_SAFE`: what
/// `unsafe` changes in them never costs an instruction.
pub const STORAGE_UNSAFE_PROBES: &[&str] = &[
    "wrapped_storage_index",
    "wrapped_storage_divisor",
    "wrapped_storage_halve",
    "wrapped_assumed_index",
    "wrapped_storage_count",
    "wrapped_storage_sum",
    "wrapped_storage_quotient",
    "wrapped_storage_widened",
];

/// Enum storage built from a narrower type by the safe `match`
/// (`STORAGE_SAFE`) against the range test it should be: LLVM loads
/// the variant from a table (ADR 0012, "The safe `match` is not free").
/// When this pair matches, U5 no longer buys anything.
pub const STORAGE_MATCH_OPERATIONS: &[Operation] = &[
    Operation::new(
        "safe enum storage from a narrower type",
        "raw_storage_widened",
        "wrapped_storage_widened",
    ),
];

/// The facet crate's default methods and a proven override equal
/// the hand-written check and operation.
pub const FACET_INT_OPERATIONS: &[Operation] = &[
    Operation::new(
        "facet wrapping_add",
        "raw_facet_wrapping_add",
        "wrapped_facet_wrapping_add",
    ),
    Operation::new(
        "facet checked_wrapping_sub",
        "raw_facet_checked_wrapping_sub",
        "wrapped_facet_checked_wrapping_sub",
    ),
    Operation::new(
        "facet leading_zeros",
        "raw_facet_leading_zeros",
        "wrapped_facet_leading_zeros",
    ),
    Operation::new(
        "facet midpoint",
        "raw_facet_midpoint",
        "wrapped_facet_midpoint",
    ),
    Operation::new(
        "facet into_i16",
        "raw_facet_into_i16",
        "wrapped_facet_into_i16",
    ),
    Operation::new(
        "facet try_into_u8",
        "raw_facet_try_into_u8",
        "wrapped_facet_try_into_u8",
    ),
    Operation::new("facet next", "raw_facet_next", "wrapped_facet_next"),
    Operation::new(
        "facet float recip",
        "raw_facet_float_recip",
        "wrapped_facet_float_recip",
    ),
    Operation::new(
        "facet float sqrt",
        "raw_facet_float_sqrt",
        "wrapped_facet_float_sqrt",
    ),
];

/// `Rescale`: calling `proof::internal::hot::rescale` with and without `facet`
/// gives the same code, and an enum-storage target's map equals a
/// primitive-storage target's with the steps clamped to the target's span,
/// its storage range test folded away.
pub const RESCALE_OPERATIONS: &[Operation] = &[
    Operation::new(
        "facet rescale half",
        "raw_facet_rescale_half",
        "wrapped_facet_rescale_half",
    ),
    Operation::new(
        "facet rescale wide",
        "raw_facet_rescale_wide",
        "wrapped_facet_rescale_wide",
    ),
    Operation::new(
        "rescale enum storage",
        "raw_rescale_enum",
        "wrapped_rescale_enum",
    ),
];

/// `Rescale`: the clamped map equals a primitive-storage target's, which does
/// not clamp. LLVM sees that the result is in the target's span.
pub const RESCALE_CLAMP_OPERATIONS: &[Operation] = &[
    Operation::new(
        "rescale clamp",
        "raw_rescale_enum",
        "wrapped_rescale_primitive",
    ),
];

/// `Rescale`: the shared map equals hand-written arithmetic of the same
/// map: the product in `u32`, half the divisor added, and the quotient.
pub const RESCALE_WRITTEN_OPERATIONS: &[Operation] = &[
    Operation::new(
        "rescale written",
        "raw_rescale_written",
        "wrapped_rescale_primitive",
    ),
];

/// Beyond integers: `FlagSet` defaults equal the hand-written
/// operation and check.
pub const FACET_KINDS_OPERATIONS: &[Operation] = &[
    Operation::new(
        "facet flags union",
        "raw_facet_flags_union",
        "wrapped_facet_flags_union",
    ),
    Operation::new(
        "facet flags known_bits",
        "raw_facet_flags_known_bits",
        "wrapped_facet_flags_known_bits",
    ),
    Operation::new(
        "facet flags from_bits_retain",
        "raw_facet_flags_retain",
        "wrapped_facet_flags_retain",
    ),
];

/// Both facet modes' operators (ADR 0038): the facet crate's `{Op}Rhs` per
/// arithmetic, level, and output equals the hand-written operation and
/// check at every opt-level.
pub const FACET_OPS_OPERATIONS: &[Operation] = &[
    Operation::new(
        "facet ops add",
        "raw_facet_ops_add",
        "wrapped_facet_ops_add",
    ),
    Operation::new(
        "facet ops friend add",
        "raw_facet_ops_friend_add",
        "wrapped_facet_ops_friend_add",
    ),
    Operation::new(
        "facet ops checked_mul",
        "raw_facet_ops_checked_mul",
        "wrapped_facet_ops_checked_mul",
    ),
    Operation::new(
        "facet ops wrapping sub",
        "raw_facet_ops_wrapping_sub",
        "wrapped_facet_ops_wrapping_sub",
    ),
    Operation::new(
        "facet ops sequential add",
        "raw_facet_ops_sequential_add",
        "wrapped_facet_ops_sequential_add",
    ),
    Operation::new(
        "facet ops saturating sub",
        "raw_facet_ops_saturating_sub",
        "wrapped_facet_ops_saturating_sub",
    ),
    Operation::new(
        "facet ops float add",
        "raw_facet_ops_float_add",
        "wrapped_facet_ops_float_add",
    ),
    Operation::new(
        "facet ops produced mul",
        "raw_facet_ops_produced_mul",
        "wrapped_facet_ops_produced_mul",
    ),
    Operation::new(
        "facet ops friend ge",
        "raw_facet_ops_friend_ge",
        "wrapped_facet_ops_friend_ge",
    ),
    Operation::new(
        "facet ops float friend ge",
        "raw_facet_ops_float_friend_ge",
        "wrapped_facet_ops_float_friend_ge",
    ),
];

/// `Reports` (the `checked` overlay): equal at opt-levels 1, s, and z; at 2
/// and 3 the MIR inliner leaves the facet crate's layers in a shape for which
/// LLVM selects a `cmov` where the hand-written code branches (ADR 0040).
pub const FACET_OPS_REPORTED_OPERATIONS: &[Operation] = &[
    Operation::new(
        "facet ops reported add",
        "raw_facet_ops_reported_add",
        "wrapped_facet_ops_reported_add",
    ),
];

/// A shift validated over a signed two-sided domain: at every opt-level
/// LLVM tests the complement of the range (`v - 101 <= 0xff36`, then
/// branch to the panic) where the hand-written code tests the range
/// (`v + 100 >= 201`), in as many instructions.
pub const FACET_OPS_SELECTED_OPERATIONS: &[Operation] = &[
    Operation::new(
        "facet ops shl",
        "raw_facet_ops_shl",
        "wrapped_facet_ops_shl",
    ),
];

/// A bitflag's `|` under a function of its domain validates once, on the result:
/// the enum's (enum on the left) and the value type's (value on the left).
pub const FLAG_OPS_OPERATIONS: &[Operation] = &[
    Operation::new(
        "flag enum union",
        "raw_flag_enum_union",
        "wrapped_flag_enum_union",
    ),
    Operation::new(
        "flag value union",
        "raw_flag_value_union",
        "wrapped_flag_value_union",
    ),
];

/// A second validation shows (`Expect::DiffEach`).
pub const FLAG_OPS_CONTROL_OPERATIONS: &[Operation] = &[
    Operation::new(
        "flag enum union validated twice",
        "raw_flag_enum_union_twice",
        "wrapped_flag_enum_union",
    ),
];

/// The text character scan's `try_make` against the hand-written table
/// scan.
pub const TEXT_SCAN_OPERATIONS: &[Operation] = &[
    Operation::new(
        "text scan try_make",
        "raw_text_scan_make",
        "wrapped_text_scan_make",
    ),
];

/// The same scan behind `try_make`'s layers.
pub const TEXT_SCAN_LAYERED_OPERATIONS: &[Operation] = &[
    Operation::new(
        "text scan try_make layered",
        "written_text_scan_make",
        "wrapped_text_scan_make",
    ),
];

/// The scan's shape before the table, a `u128` mask per byte
/// (`Expect::DiffEach`).
pub const TEXT_SCAN_CONTROL_OPERATIONS: &[Operation] = &[
    Operation::new(
        "text scan mask",
        "raw_text_scan_mask",
        "wrapped_text_scan_make",
    ),
];

/// Core's default `PartialOrd::ge` of a hand-written float-backed type against
/// the raw comparison (`asm_case_partial_ord.rs`), which typekin's explicit
/// `ge` matches.
pub const CORE_DEFAULT_GE_OPERATIONS: &[Operation] = &[
    Operation::new(
        "core default ge f32",
        "raw_core_default_ge_f32",
        "wrapped_core_default_ge_f32",
    ),
    Operation::new(
        "core default ge f64",
        "raw_core_default_ge_f64",
        "wrapped_core_default_ge_f64",
    ),
];

/// The same instructions reading different data (`Expect::DiffEach`).
pub const DATA_OPERATIONS: &[Operation] = &[
    Operation::new("data table", "raw_data_table", "wrapped_data_table"),
    Operation::new("data literal", "raw_data_literal", "wrapped_data_literal"),
];
