#![allow(unused, dead_code)]
#![feature(adt_const_params)]
#![feature(const_clone)]
#![feature(const_closures)]
#![feature(const_cmp)]
#![feature(const_convert)]
#![feature(const_default)]
#![feature(const_destruct)]
#![feature(const_iter)]
#![feature(const_ops)]
#![feature(const_trait_impl)]
#![feature(const_unsigned_bigint_helpers)]
#![feature(core_float_math)]
#![feature(derive_const)]
#![feature(negative_impls)]
#![feature(pattern_types)]
#![feature(step_trait)]

// `::alloc` for `text(std = false)` in a `std` crate
// (`fx_shadowed_prelude.rs`).
extern crate alloc;

pub use machinery::alloc::*;
pub use machinery::asm::*;
pub use machinery::asserts::*;
pub use machinery::fixture::*;
pub use machinery::ops::*;
pub use machinery::proc::*;
pub use machinery::text::*;

pub mod machinery;

// The assembly cases run in a fixture crate that picks its own features
// (`machinery/asm.rs`); here they only have to compile. Those gated by
// `not(nightly)` are never built with it: they have non-const callbacks, or
// call methods that the nightly facet moves into the prelude.
#[cfg(not(feature = "nightly"))]
mod asm_case_compile_time;
mod asm_case_data;
mod asm_case_domain_int;
mod asm_case_error;
mod asm_case_facet_int;
mod asm_case_facet_kinds;
mod asm_case_facet_ops;
#[cfg(not(feature = "nightly"))]
mod asm_case_flag_ops;
mod asm_case_my_f32;
mod asm_case_my_f64;
#[cfg(not(feature = "nightly"))]
mod asm_case_my_i32;
#[cfg(not(feature = "nightly"))]
mod asm_case_my_sequence;
mod asm_case_my_u32;
mod asm_case_my_u64_const;
#[cfg(not(feature = "nightly"))]
mod asm_case_my_unit;
#[cfg(not(feature = "nightly"))]
mod asm_case_packed;
mod asm_case_partial_ord;
#[cfg(all(feature = "nightly", feature = "unsafe"))]
mod asm_case_pattern_storage;
mod asm_case_rescale;
mod asm_case_saturating;
#[cfg(feature = "nightly")]
mod asm_case_step;
mod asm_case_storage;
mod asm_case_text_scan;
mod asm_case_within;

mod fx_bitflag;
mod fx_checked;
mod fx_clamped;
mod fx_compile_fail;
mod fx_compile_pass;
mod fx_cross_asm;
mod fx_domain;
mod fx_domain_consts;
mod fx_enum_storage;
mod fx_error;
mod fx_facet;
mod fx_facet_bitflag;
mod fx_facet_float;
mod fx_facet_int;
mod fx_facet_num;
mod fx_facet_ops;
mod fx_facet_overlays;
mod fx_facet_packed;
mod fx_facet_paired;
mod fx_facet_serde;
mod fx_facet_text;
mod fx_facet_within;
mod fx_float;
mod fx_friendship;
mod fx_hide;
mod fx_hot;
mod fx_hygiene;
mod fx_integral_neg;
mod fx_lit;
mod fx_macro_fragments;
mod fx_marker_tree;
mod fx_messages;
mod fx_miri;
mod fx_niche_storage;
mod fx_no_std;
mod fx_numeric;
mod fx_numeric_generic;
mod fx_packed;
mod fx_panic_at;
mod fx_panic_location;
mod fx_parsed;
#[cfg(all(feature = "nightly", feature = "unsafe"))]
mod fx_pattern_storage;
mod fx_pointer_width_compile;
mod fx_proof_sweep;
mod fx_rescale;
mod fx_saturating;
mod fx_shadowed_prelude;
mod fx_text;
mod fx_text_constraints;
mod fx_text_owners;
mod fx_within;

mod test_bitflag;
mod test_checked;
mod test_clamped;
mod test_domain;
mod test_domain_consts;
mod test_enum_storage;
mod test_error;
mod test_facet;
mod test_facet_bitflag;
mod test_facet_float;
mod test_facet_int;
mod test_facet_num;
mod test_facet_ops;
mod test_facet_overlays;
mod test_facet_packed;
mod test_facet_paired;
mod test_facet_serde;
mod test_facet_text;
mod test_facet_within;
mod test_float;
mod test_friendship;
mod test_hide;
mod test_hygiene;
mod test_integral_neg;
mod test_lit;
mod test_macro_fragments;
mod test_marker_tree;
mod test_messages;
mod test_niche_storage;
mod test_numeric;
mod test_numeric_generic;
mod test_packed;
mod test_panic_at;
mod test_panic_location;
mod test_parsed;
#[cfg(all(feature = "nightly", feature = "unsafe"))]
mod test_pattern_storage;
mod test_rescale;
mod test_saturating;
mod test_shadowed_prelude;
mod test_text;
mod test_text_constraints;
mod test_text_owners;
mod test_within;

mod test_asm_layout_slow;
mod test_compile_fail_slow;
mod test_compile_pass_slow;
mod test_compile_time_asm_slow;
mod test_cross_asm_slow;
mod test_data_asm_slow;
mod test_domain_asm_slow;
mod test_error_asm_slow;
mod test_facet_asm_slow;
mod test_flag_ops_asm_slow;
mod test_float_asm_slow;
mod test_hot_slow;
mod test_integral_asm_slow;
mod test_miri_slow;
mod test_no_std_slow;
mod test_packed_asm_slow;
mod test_partial_ord_asm_slow;
mod test_pointer_width_compile_slow;
mod test_proof_sweep_slow;
mod test_saturating_asm_slow;
mod test_storage_asm_slow;
mod test_text_scan_asm_slow;
mod test_within_asm_slow;
